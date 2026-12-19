use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

use bitview_primitives::{AddrHash, AddrTypeId, ByAddrType, TxOutIndex, TypeIndex};
use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_store::set_nocache;
use brk_types::{AddressBytes, OutputType};
use rayon::prelude::*;
#[cfg(debug_assertions)]
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{AnyStoredVec, BytesVec, PcoVec, ReadableVec, VecIndex, WritableVec};

use super::{
    Stores, UtxoKey,
    bulk::{
        TempDirGuard, frozen_height, open_nocache_read, open_nocache_rw, remove_if_exists,
        stream_fixed_records,
    },
    radix_h2i::{self, RadixH2i, RadixH2iWriter},
};
use crate::{Lengths, Vecs};

const PARTITIONS: usize = 32;
const PARTITION_SHIFT: u32 = 59; // top 5 bits of AddrHash -> exact radix order
const SPOOL_BUF_BYTES: usize = 256 * 1024;
const EXIT_CHECK_MASK: usize = (1 << 18) - 1;
const TXOUT_CHUNK_SHIFT: u32 = 28; // 2^28 = 268,435,456 outputs -> 1.0 GiB per TypeIndex chunk
const TXIN_CHUNK_SHIFT: u32 = 28;
const ADDR_BYTES_CHUNK_TARGET: usize = 1024 * 1024 * 1024; // <= 1.0 GiB RAM per addrs.*.bytes chunk
const PASS2A_PAR_CHUNKS: usize = 4; // deduplicate 4 partitions in parallel in Pass 2A
const RECENT_MAINNET_BITS: u32 = 26; // 67.1M x 8 B = 512 MiB exact recent-addr cache
const RECENT_SMALL_BITS: u32 = 16; // 64K x 8 B = 512 KiB for small/regtest syncs
const RECENT_LARGE_BACKLOG: u32 = 100_000;

const PAYLOAD_LENS: [usize; 8] = [65, 33, 20, 20, 20, 32, 32, 2];
/// Which address types keep stored `addrs.*.bytes` (`p2pk65`, `p2pk33`, `p2tr`, `p2a`); the other
/// four (`p2pkh`, `p2sh`, `p2wpkh`, `p2wsh`) store only PCO `first_txout` and derive bytes from
/// `.blk` on demand.
const KEEPS_BYTES: [bool; 8] = [true, true, false, false, false, false, true, true];

const fn addr_type_idx(output_type: OutputType) -> u8 {
    match output_type {
        OutputType::P2PK65 => 0,
        OutputType::P2PK33 => 1,
        OutputType::P2PKH => 2,
        OutputType::P2SH => 3,
        OutputType::P2WPKH => 4,
        OutputType::P2WSH => 5,
        OutputType::P2TR => 6,
        OutputType::P2A => 7,
        _ => unreachable!(),
    }
}

const fn payload_len(at: u8) -> usize {
    PAYLOAD_LENS[at as usize]
}

const fn pack_part_key(at: u8, addr_hash: u64) -> u64 {
    (1u64 << 63) | ((at as u64) << 59) | (addr_hash & ((1u64 << 59) - 1))
}

fn pack_occ_meta(txout_index: u64, at: u8, has_bytes: bool) -> [u8; 5] {
    debug_assert!(txout_index < (1u64 << 36));
    let v = txout_index | ((at as u64) << 36) | ((has_bytes as u64) << 39);
    let b = v.to_le_bytes();
    [b[0], b[1], b[2], b[3], b[4]]
}

fn unpack_occ_meta(b: [u8; 5]) -> (u64, u8, bool) {
    let v = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], 0, 0, 0]);
    let txout_index = v & ((1u64 << 36) - 1);
    let at = ((v >> 36) & 7) as u8;
    let has_bytes = (v >> 39) != 0;
    (txout_index, at, has_bytes)
}

fn write_uvarint(mut v: u64, w: &mut impl Write) -> io::Result<()> {
    let mut buf = [0u8; 10];
    let mut n = 0usize;
    while v >= 0x80 {
        buf[n] = (v as u8) | 0x80;
        v >>= 7;
        n += 1;
    }
    buf[n] = v as u8;
    w.write_all(&buf[..=n])
}

fn read_uvarint(r: &mut impl Read) -> io::Result<Option<u64>> {
    let mut v = 0u64;
    let mut shift = 0u32;
    let mut byte = [0u8; 1];
    loop {
        match r.read(&mut byte)? {
            0 => {
                if shift == 0 {
                    return Ok(None);
                }
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated uvarint in deferred h2i spool",
                ));
            }
            _ => {
                let b = byte[0];
                v |= u64::from(b & 0x7f) << shift;
                if (b & 0x80) == 0 {
                    return Ok(Some(v));
                }
                shift += 7;
                if shift >= 64 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "uvarint overflow in deferred h2i spool",
                    ));
                }
            }
        }
    }
}

/// Zero-false-positive direct-mapped cache of recently seen `(addr_type, addr_hash)` pairs.
///
/// Only returns `true` when the exact `(addr_type, addr_hash)` is currently in its slot,
/// guaranteeing that the first occurrence of every unique address always writes its payload bytes.
struct ExactRecentAddrSet {
    slots: Vec<u64>,
    mask: usize,
    shift: u32,
}

impl ExactRecentAddrSet {
    fn for_backlog(remaining: u32) -> Self {
        let bits = if remaining >= RECENT_LARGE_BACKLOG {
            RECENT_MAINNET_BITS
        } else {
            RECENT_SMALL_BITS
        };
        let len = 1usize << bits;
        Self {
            slots: vec![0u64; len],
            mask: len - 1,
            shift: bits,
        }
    }

    /// Returns `true` iff this exact `(at, addr_hash)` was already recorded (payload can be omitted).
    fn seen_or_insert(&mut self, at: u8, addr_hash: u64) -> bool {
        let idx = (addr_hash as usize) & self.mask;
        // Pack occupied=1 (bit 63), at (bits 56..59), and all upper bits of addr_hash above `shift`.
        // Since shift >= 16, addr_hash >> shift fits in at most 48 bits -> 100% lossless!
        let tag = (1u64 << 63) | ((at as u64) << 56) | (addr_hash >> self.shift);
        let slot = &mut self.slots[idx];
        if *slot == tag {
            return true;
        }
        *slot = tag;
        false
    }
}

/// 32-way radix-partitioned spool written sequentially during Stage 1 (`h2i_deferred == true`).
///
/// Each partition `p = (addr_hash >> 59)` holds records in strict ascending `txout_index` order.
/// Flushed atomically alongside `stores/lengths` via `h2i_spool_lens.dat` for clean Ctrl+C resume.
pub(crate) struct DeferredH2iSpool {
    stores_dir: PathBuf,
    files: Vec<File>,
    bufs: Vec<Vec<u8>>,
    lens: [u64; PARTITIONS],
    recent: ExactRecentAddrSet,
}

impl DeferredH2iSpool {
    pub(crate) fn spool_path(stores_dir: &Path, p: usize) -> PathBuf {
        stores_dir.join(format!("h2i_p{p:02}.spool"))
    }

    pub(crate) fn lens_path(stores_dir: &Path) -> PathBuf {
        stores_dir.join("h2i_spool_lens.dat")
    }

    pub(crate) fn open_resumed(stores_dir: &Path, remaining: u32) -> Result<Self> {
        let lens = read_spool_lens(stores_dir)?;
        let mut files = Vec::with_capacity(PARTITIONS);
        let mut bufs = Vec::with_capacity(PARTITIONS);
        for (p, &saved_len) in lens.iter().enumerate() {
            let path = Self::spool_path(stores_dir, p);
            let mut file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)?;
            set_nocache(&file);
            let actual_len = file.metadata()?.len();
            if actual_len < saved_len {
                return Err(Error::InvalidData(
                    "deferred h2i spool shorter than its saved length",
                ));
            }
            if actual_len > saved_len {
                file.set_len(saved_len)?;
            }
            file.seek(SeekFrom::Start(saved_len))?;
            files.push(file);
            bufs.push(Vec::with_capacity(SPOOL_BUF_BYTES));
        }
        Ok(Self {
            stores_dir: stores_dir.to_path_buf(),
            files,
            bufs,
            lens,
            recent: ExactRecentAddrSet::for_backlog(remaining),
        })
    }

    pub(crate) fn record(
        &mut self,
        output_type: OutputType,
        addr_hash: AddrHash,
        txout_index: TxOutIndex,
        script: &bitcoin::ScriptBuf,
    ) -> io::Result<()> {
        let h = *addr_hash;
        let at = addr_type_idx(output_type);
        let p = (h >> PARTITION_SHIFT) as usize;
        // In debug builds, spool payloads on every occurrence of stored-bytes types so Pass 2A
        // catches any 64-bit AddrHash collision even within the recent-address cache window.
        let has_bytes =
            KEEPS_BYTES[at as usize] && (cfg!(debug_assertions) || !self.recent.seen_or_insert(at, h));
        let meta = pack_occ_meta(u64::from(txout_index), at, has_bytes);

        let buf = &mut self.bufs[p];
        let need = 13 + if has_bytes { payload_len(at) } else { 0 };
        if buf.len() + need > SPOOL_BUF_BYTES {
            self.files[p].write_all(buf)?;
            self.lens[p] += buf.len() as u64;
            buf.clear();
        }
        buf.extend_from_slice(&h.to_le_bytes());
        buf.extend_from_slice(&meta);
        if has_bytes {
            let payload = AddressBytes::script_payload(script, output_type)
                .expect("valid address script payload");
            debug_assert_eq!(payload.len(), payload_len(at));
            buf.extend_from_slice(payload);
        }
        Ok(())
    }

    pub(crate) fn flush_and_save_lens(&mut self) -> Result<()> {
        for p in 0..PARTITIONS {
            if !self.bufs[p].is_empty() {
                self.files[p].write_all(&self.bufs[p])?;
                self.lens[p] += self.bufs[p].len() as u64;
                self.bufs[p].clear();
            }
        }
        write_spool_lens(&self.stores_dir, &self.lens)
    }

    pub(crate) fn is_flushed(&self) -> bool {
        self.bufs.iter().all(Vec::is_empty)
    }

    pub(crate) fn remove_all(stores_dir: &Path) -> Result<()> {
        remove_if_exists(&Self::lens_path(stores_dir))?;
        for p in 0..PARTITIONS {
            remove_if_exists(&Self::spool_path(stores_dir, p))?;
        }
        Ok(())
    }
}

fn read_spool_lens(stores_dir: &Path) -> Result<[u64; PARTITIONS]> {
    let path = DeferredH2iSpool::lens_path(stores_dir);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok([0u64; PARTITIONS]),
        Err(err) => return Err(err.into()),
    };
    if bytes.len() != PARTITIONS * 8 {
        return Err(Error::InvalidData("h2i_spool_lens.dat length mismatch"));
    }
    let mut lens = [0u64; PARTITIONS];
    for (slot, chunk) in lens.iter_mut().zip(bytes.as_chunks::<8>().0) {
        *slot = u64::from_le_bytes(*chunk);
    }
    Ok(lens)
}

fn write_spool_lens(stores_dir: &Path, lens: &[u64; PARTITIONS]) -> Result<()> {
    debug_assert!(
        Exit::is_locked(),
        "h2i spool lengths written outside the exit lock"
    );
    let mut raw = Vec::with_capacity(PARTITIONS * 8);
    for &l in lens {
        raw.extend_from_slice(&l.to_le_bytes());
    }
    let path = DeferredH2iSpool::lens_path(stores_dir);
    let pending = path.with_extension("pending");
    fs::write(&pending, &raw)?;
    fs::rename(&pending, &path)?;
    Ok(())
}

/// Fast flat open-addressed set of packed 64-bit partition keys (`0` = empty).
struct PartKeySet {
    keys: Vec<u64>,
    mask: usize,
    shift: u32,
    len: usize,
    grow_at: usize,
}

impl PartKeySet {
    fn with_expected(expected: usize) -> Self {
        let cap = (expected.saturating_mul(10) / 7)
            .max(1 << 14)
            .next_power_of_two();
        let bits = cap.trailing_zeros();
        Self {
            keys: vec![0u64; cap],
            mask: cap - 1,
            shift: 64 - bits,
            len: 0,
            grow_at: (cap * 73) / 100,
        }
    }

    fn insert(&mut self, key: u64) -> bool {
        debug_assert_ne!(key, 0);
        if self.len >= self.grow_at {
            self.grow();
        }
        let mut slot = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize;
        loop {
            let cur = self.keys[slot];
            if cur == 0 {
                self.keys[slot] = key;
                self.len += 1;
                return true;
            }
            if cur == key {
                return false;
            }
            slot = (slot + 1) & self.mask;
        }
    }

    fn grow(&mut self) {
        let new_cap = self.keys.len() * 2;
        let new_mask = new_cap - 1;
        let new_shift = 64 - new_cap.trailing_zeros();
        let mut new_keys = vec![0u64; new_cap];
        for &k in &self.keys {
            if k != 0 {
                let mut slot = (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> new_shift) as usize;
                while new_keys[slot] != 0 {
                    slot = (slot + 1) & new_mask;
                }
                new_keys[slot] = k;
            }
        }
        self.keys = new_keys;
        self.mask = new_mask;
        self.shift = new_shift;
        self.grow_at = (new_cap * 73) / 100;
    }
}

/// Fast flat open-addressed map `packed_key -> u32 TypeIndex` (`0` key = empty).
struct PartKeyMap {
    keys: Vec<u64>,
    vals: Vec<u32>,
    mask: usize,
    shift: u32,
}

impl PartKeyMap {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            vals: Vec::new(),
            mask: 0,
            shift: 0,
        }
    }

    fn reset_for(&mut self, exact_unique: usize) {
        let cap = (exact_unique.saturating_mul(100) / 72)
            .max(1 << 14)
            .next_power_of_two();
        if self.keys.len() == cap {
            self.keys.fill(0);
        } else {
            self.keys = vec![0u64; cap];
            self.vals = vec![0u32; cap];
        }
        self.mask = cap - 1;
        self.shift = 64 - cap.trailing_zeros();
    }

    /// Looks up `key`; if absent, inserts `on_new()` and returns `(ti, true)`, else `(existing, false)`.
    fn get_or_insert(&mut self, key: u64, on_new: impl FnOnce() -> u32) -> (u32, bool) {
        debug_assert_ne!(key, 0);
        let mut slot = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize;
        loop {
            let cur = self.keys[slot];
            if cur == 0 {
                let v = on_new();
                self.keys[slot] = key;
                self.vals[slot] = v;
                return (v, true);
            }
            if cur == key {
                return (self.vals[slot], false);
            }
            slot = (slot + 1) & self.mask;
        }
    }
}

type SpoolRecord<'a> = (u64, u64, u8, Option<&'a [u8]>);

/// Reads records sequentially from one `h2i_p{p}.spool` file.
struct SpoolReader {
    reader: BufReader<File>,
    remaining: u64,
}

impl SpoolReader {
    fn open(path: &Path) -> io::Result<Self> {
        let file = open_nocache_read(path)?;
        let remaining = file.metadata()?.len();
        Ok(Self {
            reader: BufReader::with_capacity(1024 * 1024, file),
            remaining,
        })
    }

    fn next_record<'a>(&mut self, payload_buf: &'a mut [u8; 65]) -> io::Result<Option<SpoolRecord<'a>>> {
        if self.remaining == 0 {
            return Ok(None);
        }
        let mut hdr = [0u8; 13];
        self.reader.read_exact(&mut hdr)?;
        self.remaining -= 13;
        let addr_hash = u64::from_le_bytes(hdr[0..8].try_into().unwrap());
        let (txout_index, at, has_bytes) = unpack_occ_meta(hdr[8..13].try_into().unwrap());
        if has_bytes {
            let plen = payload_len(at);
            self.reader.read_exact(&mut payload_buf[..plen])?;
            self.remaining -= plen as u64;
            Ok(Some((addr_hash, txout_index, at, Some(&payload_buf[..plen]))))
        } else {
            Ok(Some((addr_hash, txout_index, at, None)))
        }
    }
}

/// Resolves all deferred `h2i_p{00..31}.spool` partitions into:
/// - `vecs.addrs.*.first_index`, `vecs.addrs.*.first_txout`, & `vecs.addrs.*.bytes`
/// - `h2i_frozen_{0..7}.bin` (`RadixH2i`) + live tail Fjall `h2i0..7`
/// - `vecs.outputs.type_index` & `vecs.inputs.type_index`
/// - patched `stores.utxos` (bottom-level clean rewrite)
///
/// Returns `Ok(Some(final_lengths))` on completion, or `Ok(None)` if `exit` triggered early.
pub(crate) fn bulk_resolve_h2i(
    stores: &mut Stores,
    vecs: &mut Vecs,
    lengths: &Lengths,
    exit: &Exit,
) -> Result<Option<Lengths>> {
    let total_start = Instant::now();
    let tmp = TempDirGuard::create(stores.stores_dir(), "h2i_bulk_tmp")?;
    let total_outputs = lengths.txout_index.to_usize();
    let total_inputs = lengths.txin_index.to_usize();
    let total_heights = lengths.height.to_usize();

    // --- Pass 2A: Deduplicate each of the 32 partitions in parallel batches of 4 ---
    let t2a = Instant::now();
    let mut uniq_counts = [0usize; PARTITIONS];
    for batch in (0..PARTITIONS).collect::<Vec<_>>().chunks(PASS2A_PAR_CHUNKS) {
        if exit.is_shutting_down() {
            return Ok(None);
        }
        let batch_res: Result<Vec<(usize, usize)>> = batch
            .par_iter()
            .map(|&p| -> Result<(usize, usize)> {
                let spool_path = DeferredH2iSpool::spool_path(stores.stores_dir(), p);
                let spool_len = fs::metadata(&spool_path).map_or(0, |m| m.len()) as usize;
                // Estimate unique addresses (~1/52 of raw spool bytes on mainnet, min 16K).
                let expected = (spool_len / 52).max(16_384);
                let mut set = PartKeySet::with_expected(expected);
                #[cfg(debug_assertions)]
                let mut debug_arena: Vec<u8> = Vec::new();
                #[cfg(debug_assertions)]
                let mut debug_payloads: FxHashMap<u64, (usize, u8)> = FxHashMap::default();
                let mut reader = SpoolReader::open(&spool_path)?;
                let uniq_path = tmp.path().join(format!("uniq_p{p:02}.spool"));
                let mut writer = BufWriter::with_capacity(256 * 1024, open_nocache_rw(&uniq_path)?);
                let mut payload_buf = [0u8; 65];
                let mut prev_txout = 0u64;
                let mut count = 0usize;
                let mut seen = 0usize;
                while let Some((addr_hash, txout_index, at, payload)) =
                    reader.next_record(&mut payload_buf)?
                {
                    if (seen & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                        return Ok((p, usize::MAX));
                    }
                    seen += 1;
                    let key = pack_part_key(at, addr_hash);
                    let is_new = set.insert(key);
                    if is_new {
                        debug_assert_eq!(
                            payload.is_some(),
                            KEEPS_BYTES[at as usize],
                            "first occurrence payload presence must match KEEPS_BYTES"
                        );
                        #[cfg(debug_assertions)]
                        if let Some(bytes) = payload {
                            let off = debug_arena.len();
                            debug_arena.extend_from_slice(bytes);
                            debug_payloads.insert(key, (off, bytes.len() as u8));
                        }
                        let delta = txout_index
                            .checked_sub(prev_txout)
                            .ok_or(Error::InvalidData("deferred h2i spool out of txout order"))?;
                        prev_txout = txout_index;
                        write_uvarint((delta << 3) | u64::from(at), &mut writer)?;
                        count += 1;
                    }
                    #[cfg(debug_assertions)]
                    if !is_new
                        && KEEPS_BYTES[at as usize]
                        && let Some(bytes) = payload
                        && let Some(&(off, len)) = debug_payloads.get(&key)
                        && &debug_arena[off..off + usize::from(len)] != bytes
                    {
                        return Err(Error::Internal("Address hash collision in deferred h2i"));
                    }
                }
                writer.flush()?;
                Ok((p, count))
            })
            .collect();
        for (p, count) in batch_res? {
            if count == usize::MAX || exit.is_shutting_down() {
                return Ok(None);
            }
            uniq_counts[p] = count;
        }
    }
    let total_unique: usize = uniq_counts.iter().sum();
    info!(
        "Deferred h2i Pass 2A: deduplicated {total_unique} unique addresses across 32 partitions in {:.2?}",
        t2a.elapsed()
    );

    // --- Pass 2-Merge: 32-way merge -> exact canonical TypeIndex + addrs.*.first_index ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2m = Instant::now();
    let frozen_h = frozen_height(total_heights);
    let first_txout_by_height: Vec<u64> = vecs
        .outputs
        .first_txout_index
        .collect_range_at(0, total_heights)
        .into_iter()
        .map(u64::from)
        .collect();

    {
        let _lock = exit.lock();
        truncate_addr_first_indexes(vecs)?;
        vecs.addrs.p2pkh.first_txout.truncate_if_needed_at(0)?;
        vecs.addrs.p2sh.first_txout.truncate_if_needed_at(0)?;
        vecs.addrs.p2wpkh.first_txout.truncate_if_needed_at(0)?;
        vecs.addrs.p2wsh.first_txout.truncate_if_needed_at(0)?;
    }

    let mut uniq_readers: Vec<BufReader<File>> = (0..PARTITIONS)
        .map(|p| {
            open_nocache_read(&tmp.path().join(format!("uniq_p{p:02}.spool")))
                .map(|f| BufReader::with_capacity(256 * 1024, f))
        })
        .collect::<io::Result<_>>()?;
    let mut ti_writers: Vec<BufWriter<File>> = (0..PARTITIONS)
        .map(|p| {
            open_nocache_rw(&tmp.path().join(format!("ti_p{p:02}.spool")))
                .map(|f| BufWriter::with_capacity(256 * 1024, f))
        })
        .collect::<io::Result<_>>()?;

    let mut prev_txouts = [0u64; PARTITIONS];
    let mut heap: BinaryHeap<Reverse<(u64, u8, u8)>> = BinaryHeap::with_capacity(PARTITIONS);
    for (p, reader) in uniq_readers.iter_mut().enumerate() {
        if let Some(v) = read_uvarint(reader)? {
            let delta = v >> 3;
            let at = (v & 7) as u8;
            prev_txouts[p] = delta;
            heap.push(Reverse((delta, at, p as u8)));
        }
    }

    let mut next_ti = [0u32; 8];
    let mut frozen_addr_counts = [0u32; 8];
    let mut frozen_captured = false;
    let mut next_height = 0usize;
    let mut merged = 0usize;

    while let Some(Reverse((txout, at, p_u8))) = heap.pop() {
        if (merged & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
            return Ok(None);
        }
        merged += 1;
        while next_height < total_heights && txout >= first_txout_by_height[next_height] {
            if next_height == frozen_h {
                frozen_addr_counts = next_ti;
                frozen_captured = true;
            }
            push_addr_first_indexes(vecs, &next_ti);
            next_height += 1;
        }
        let ti = next_ti[at as usize];
        next_ti[at as usize] = ti.checked_add(1).expect("TypeIndex fits in u32");
        let keep_going = match at {
            2 => push_first_txout(&mut vecs.addrs.p2pkh.first_txout, txout, exit)?,
            3 => push_first_txout(&mut vecs.addrs.p2sh.first_txout, txout, exit)?,
            4 => push_first_txout(&mut vecs.addrs.p2wpkh.first_txout, txout, exit)?,
            5 => push_first_txout(&mut vecs.addrs.p2wsh.first_txout, txout, exit)?,
            _ => true,
        };
        if !keep_going {
            return Ok(None);
        }
        let p = p_u8 as usize;
        ti_writers[p].write_all(&ti.to_le_bytes())?;

        if let Some(v) = read_uvarint(&mut uniq_readers[p])? {
            let next_txout = prev_txouts[p] + (v >> 3);
            let next_at = (v & 7) as u8;
            prev_txouts[p] = next_txout;
            heap.push(Reverse((next_txout, next_at, p_u8)));
        }
    }
    while next_height < total_heights {
        if next_height == frozen_h {
            frozen_addr_counts = next_ti;
            frozen_captured = true;
        }
        push_addr_first_indexes(vecs, &next_ti);
        next_height += 1;
    }
    if !frozen_captured {
        frozen_addr_counts = next_ti;
    }
    if frozen_h == 0 {
        frozen_addr_counts = [0u32; 8];
    }

    if exit.is_shutting_down() {
        return Ok(None);
    }
    {
        let _lock = exit.lock();
        vecs.addrs.p2pkh.first_txout.write()?;
        vecs.addrs.p2sh.first_txout.write()?;
        vecs.addrs.p2wpkh.first_txout.write()?;
        vecs.addrs.p2wsh.first_txout.write()?;
    }

    for w in &mut ti_writers {
        w.flush()?;
    }
    drop(ti_writers);
    drop(uniq_readers);
    for p in 0..PARTITIONS {
        remove_if_exists(&tmp.path().join(format!("uniq_p{p:02}.spool")))?;
    }
    debug_assert_eq!(merged, total_unique);

    let final_lengths = lengths_with_addrs(lengths, &next_ti);
    info!(
        "Deferred h2i Pass 2-Merge: assigned {merged} canonical TypeIndexes in {:.2?}",
        t2m.elapsed()
    );

    // --- Pass 2B: Stream 32 partitions -> RadixH2i + live h2i + addrs.*.bytes chunks + out_ti chunks ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2b = Instant::now();

    let mut radix_writers: Vec<Option<RadixH2iWriter>> = Vec::with_capacity(8);
    for &id in AddrTypeId::ALL {
        let fc = frozen_addr_counts[id as usize];
        if fc > 0 {
            let bits = if (fc as usize) >= radix_h2i::RADIX24_THRESHOLD {
                24
            } else {
                16
            };
            radix_writers.push(Some(RadixH2iWriter::create(
                stores.stores_dir(),
                id,
                fc,
                bits,
            )?));
        } else {
            radix_writers.push(None);
        }
    }

    let addr_chunk_addrs: [usize; 8] = std::array::from_fn(|at| {
        (ADDR_BYTES_CHUNK_TARGET / payload_len(at as u8)).max(16_384)
    });
    let mut addr_bytes_writers: Vec<Vec<BufWriter<File>>> = Vec::with_capacity(8);
    for at in 0..8 {
        if !KEEPS_BYTES[at] {
            addr_bytes_writers.push(Vec::new());
            continue;
        }
        let n_addrs = next_ti[at] as usize;
        let n_chunks = n_addrs.div_ceil(addr_chunk_addrs[at]);
        let mut ws = Vec::with_capacity(n_chunks);
        for c in 0..n_chunks {
            let p = tmp.path().join(format!("addr_bytes_{at}_{c:02}.spool"));
            ws.push(BufWriter::with_capacity(256 * 1024, open_nocache_rw(&p)?));
        }
        addr_bytes_writers.push(ws);
    }

    let num_out_chunks = total_outputs.div_ceil(1usize << TXOUT_CHUNK_SHIFT);
    let mut out_ti_writers: Vec<BufWriter<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp.path().join(format!("out_ti_{c:02}.spool")))
                .map(|f| BufWriter::with_capacity(256 * 1024, f))
        })
        .collect::<io::Result<_>>()?;

    let mut part_map = PartKeyMap::new();
    let mut radix_entries: [Vec<(u64, u32)>; 8] = Default::default();
    let mut live_h2i: [Vec<(u64, u32)>; 8] = Default::default();
    let mut ti_list: Vec<u32> = Vec::new();
    let mut payload_buf = [0u8; 65];
    let mut out_rec = [0u8; 8];
    let out_mask = (1u64 << TXOUT_CHUNK_SHIFT) - 1;

    for (p, &u_count) in uniq_counts.iter().enumerate() {
        if exit.is_shutting_down() {
            return Ok(None);
        }
        let ti_path = tmp.path().join(format!("ti_p{p:02}.spool"));
        ti_list.clear();
        ti_list.reserve(u_count);
        {
            let f = open_nocache_read(&ti_path)?;
            let mut r = BufReader::with_capacity(1024 * 1024, f);
            let mut raw = vec![0u8; u_count * 4];
            r.read_exact(&mut raw)?;
            for chunk in raw.as_chunks::<4>().0 {
                ti_list.push(u32::from_le_bytes(*chunk));
            }
        }
        remove_if_exists(&ti_path)?;

        part_map.reset_for(u_count);
        let mut reader = SpoolReader::open(&DeferredH2iSpool::spool_path(stores.stores_dir(), p))?;
        let mut uniq_idx = 0usize;
        let mut seen = 0usize;

        while let Some((addr_hash, txout_index, at, payload)) =
            reader.next_record(&mut payload_buf)?
        {
            if (seen & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                return Ok(None);
            }
            seen += 1;
            let key = pack_part_key(at, addr_hash);
            let (ti, is_new) = part_map.get_or_insert(key, || {
                let v = ti_list[uniq_idx];
                uniq_idx += 1;
                v
            });
            if is_new {
                let at_usize = at as usize;
                if ti < frozen_addr_counts[at_usize] {
                    radix_entries[at_usize].push((addr_hash, ti));
                } else {
                    live_h2i[at_usize].push((addr_hash, ti));
                }
                if KEEPS_BYTES[at_usize] {
                    let bytes = payload.expect("first occurrence carries payload bytes");
                    let chunk_sz = addr_chunk_addrs[at_usize];
                    let chunk_idx = (ti as usize) / chunk_sz;
                    let local_ti = ((ti as usize) - chunk_idx * chunk_sz) as u32;
                    let w = &mut addr_bytes_writers[at_usize][chunk_idx];
                    w.write_all(&local_ti.to_le_bytes())?;
                    w.write_all(bytes)?;
                }
            }
            let out_chunk = (txout_index >> TXOUT_CHUNK_SHIFT) as usize;
            let out_off = (txout_index & out_mask) as u32;
            out_rec[0..4].copy_from_slice(&out_off.to_le_bytes());
            out_rec[4..8].copy_from_slice(&ti.to_le_bytes());
            out_ti_writers[out_chunk].write_all(&out_rec)?;
        }
        debug_assert_eq!(uniq_idx, u_count);

        for (entries, rw_opt) in radix_entries.iter_mut().zip(&mut radix_writers) {
            if !entries.is_empty() {
                entries.par_sort_unstable_by_key(|&(k, _)| k);
                if let Some(rw) = rw_opt.as_mut() {
                    rw.write_sorted_chunk(entries)?;
                }
                entries.clear();
            }
        }
    }

    // Free Pass 2B hash map and flush chunk writers before Pass 2C.
    drop(part_map);
    drop(ti_list);
    drop(radix_entries);
    for ws in &mut addr_bytes_writers {
        for w in ws {
            w.flush()?;
        }
    }
    drop(addr_bytes_writers);
    for w in &mut out_ti_writers {
        w.flush()?;
    }
    drop(out_ti_writers);

    // Finish static RadixH2i files and ingest live tail h2i0..7 in parallel.
    if exit.is_shutting_down() {
        return Ok(None);
    }
    {
        let _lock = exit.lock();
        for (at, rw_opt) in radix_writers.into_iter().enumerate() {
            let id = AddrTypeId::ALL[at];
            if let Some(rw) = rw_opt {
                let table = rw.finish()?;
                stores.set_frozen_h2i(id, Some(Arc::new(table)));
            } else {
                stores.set_frozen_h2i(id, None);
                remove_if_exists(&RadixH2i::path_in(stores.stores_dir(), id))?;
            }
        }
    }
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let live_by_type = ByAddrType::from_fn(|id| std::mem::take(&mut live_h2i[id as usize]));
    if !stores.bulk_ingest_live_h2i(live_by_type, exit)? {
        return Ok(None);
    }

    info!(
        "Deferred h2i Pass 2B: wrote RadixH2i + live h2i + chunk spools in {:.2?}",
        t2b.elapsed()
    );

    // --- Pass 2C-1: Assemble vecs.addrs.<type>.bytes ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2c1 = Instant::now();
    if !assemble_all_addr_bytes(vecs, &next_ti, &addr_chunk_addrs, tmp.path(), exit)? {
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-1: assembled all addrs.*.bytes in {:.2?}",
        t2c1.elapsed()
    );

    // --- Pass 2C-2: Pre-bucket inputs.txout_index and live utxos by txout chunk ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2c2 = Instant::now();
    let mut in_by_out_writers: Vec<BufWriter<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp.path().join(format!("in_by_out_{c:02}.spool")))
                .map(|f| BufWriter::with_capacity(256 * 1024, f))
        })
        .collect::<io::Result<_>>()?;

    let mut txin_idx = 0u64;
    let mut io_err: Option<io::Error> = None;
    let mut aborted = false;
    let mut rec9 = [0u8; 9];
    vecs.inputs
        .txout_index
        .for_each_range_at(0, total_inputs, |txout| {
            if io_err.is_some() || aborted {
                return;
            }
            if (txin_idx as usize) & EXIT_CHECK_MASK == 0 && exit.is_shutting_down() {
                aborted = true;
                return;
            }
            if !txout.is_coinbase() {
                debug_assert!(txin_idx < (1u64 << 40), "txin_idx above 2^40");
                let txout_u = u64::from(txout);
                let chunk = (txout_u >> TXOUT_CHUNK_SHIFT) as usize;
                let off = (txout_u & out_mask) as u32;
                let ti_bytes = txin_idx.to_le_bytes();
                rec9[0..5].copy_from_slice(&ti_bytes[0..5]);
                rec9[5..9].copy_from_slice(&off.to_le_bytes());
                if let Err(e) = in_by_out_writers[chunk].write_all(&rec9) {
                    io_err = Some(e);
                }
            }
            txin_idx += 1;
        });
    if let Some(e) = io_err {
        return Err(e.into());
    }
    if aborted {
        return Ok(None);
    }
    for w in &mut in_by_out_writers {
        w.flush()?;
    }
    drop(in_by_out_writers);

    let mut utxo_by_out_writers: Vec<BufWriter<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp.path().join(format!("utxo_by_out_{c:02}.spool")))
                .map(|f| BufWriter::with_capacity(128 * 1024, f))
        })
        .collect::<io::Result<_>>()?;
    let mut live_addr_utxos = 0u32;
    let mut rec8 = [0u8; 8];
    for (scanned, item) in stores.utxos().entries.range::<UtxoKey>(..).enumerate() {
        if (scanned & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
            return Ok(None);
        }
        let (_, utxo) = item?;
        if utxo.output_type().is_addr() {
            let txout_u = u64::from(utxo.txout_index());
            let chunk = (txout_u >> TXOUT_CHUNK_SHIFT) as usize;
            let off = (txout_u & out_mask) as u32;
            rec8[0..4].copy_from_slice(&live_addr_utxos.to_le_bytes());
            rec8[4..8].copy_from_slice(&off.to_le_bytes());
            utxo_by_out_writers[chunk].write_all(&rec8)?;
            live_addr_utxos = live_addr_utxos
                .checked_add(1)
                .expect("live_addr_utxos fits in u32");
        }
    }
    for w in &mut utxo_by_out_writers {
        w.flush()?;
    }
    drop(utxo_by_out_writers);
    info!(
        "Deferred h2i Pass 2C-2: bucketed {total_inputs} inputs & {live_addr_utxos} addr UTXOs in {:.2?}",
        t2c2.elapsed()
    );

    // --- Pass 2C-3: Assemble outputs.type_index + resolve inputs & live UTXOs ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2c3 = Instant::now();
    {
        let _lock = exit.lock();
        vecs.outputs.type_index.truncate_if_needed_at(0)?;
    }

    let num_in_chunks = total_inputs.div_ceil(1usize << TXIN_CHUNK_SHIFT);
    let mut in_by_in_writers: Vec<BufWriter<File>> = (0..num_in_chunks)
        .map(|k| {
            open_nocache_rw(&tmp.path().join(format!("in_by_in_{k:02}.spool")))
                .map(|f| BufWriter::with_capacity(256 * 1024, f))
        })
        .collect::<io::Result<_>>()?;

    let mut utxo_ti = vec![0u32; live_addr_utxos as usize];
    let mut op_return_n = 0u32;
    let mut p2ms_n = 0u32;
    let mut empty_n = 0u32;
    let mut unknown_n = 0u32;
    let in_mask = (1u64 << TXIN_CHUNK_SHIFT) - 1;
    let mut read_buf = vec![0u8; 1024 * 1024];

    for c in 0..num_out_chunks {
        if exit.is_shutting_down() {
            return Ok(None);
        }
        let chunk_start = c << TXOUT_CHUNK_SHIFT;
        let chunk_end = ((c + 1) << TXOUT_CHUNK_SHIFT).min(total_outputs);
        let chunk_len = chunk_end - chunk_start;
        let mut slice = vec![TypeIndex::from(0u32); chunk_len];

        // Fill non-address outputs sequentially from `outputs.output_type`.
        let mut i = 0usize;
        vecs.outputs
            .output_type
            .for_each_range_at(chunk_start, chunk_end, |ot| {
                match ot {
                    OutputType::OpReturn => {
                        slice[i] = TypeIndex::from(op_return_n);
                        op_return_n += 1;
                    }
                    OutputType::P2MS => {
                        slice[i] = TypeIndex::from(p2ms_n);
                        p2ms_n += 1;
                    }
                    OutputType::EmptyScript => {
                        slice[i] = TypeIndex::from(empty_n);
                        empty_n += 1;
                    }
                    OutputType::UnknownScript => {
                        slice[i] = TypeIndex::from(unknown_n);
                        unknown_n += 1;
                    }
                    _ => {}
                }
                i += 1;
            });

        // Scatter address outputs from `out_ti_{c}.spool`.
        let out_path = tmp.path().join(format!("out_ti_{c:02}.spool"));
        stream_fixed_records(&out_path, 8, &mut read_buf, |rec| {
            let off = u32::from_le_bytes(rec[0..4].try_into().unwrap()) as usize;
            let ti = u32::from_le_bytes(rec[4..8].try_into().unwrap());
            slice[off] = TypeIndex::from(ti);
            Ok(())
        })?;
        remove_if_exists(&out_path)?;

        // Append chunk to `outputs.type_index` and flush immediately under exit.lock().
        for &ti in &slice {
            vecs.outputs.type_index.push(ti);
        }
        if exit.is_shutting_down() {
            return Ok(None);
        }
        {
            let _lock = exit.lock();
            vecs.outputs.type_index.write()?;
        }

        // Resolve inputs whose spent output lives in this chunk.
        let in_path = tmp.path().join(format!("in_by_out_{c:02}.spool"));
        stream_fixed_records(&in_path, 9, &mut read_buf, |rec| {
            let txin_u = u64::from_le_bytes([rec[0], rec[1], rec[2], rec[3], rec[4], 0, 0, 0]);
            let out_off = u32::from_le_bytes(rec[5..9].try_into().unwrap()) as usize;
            let ti = u32::from(slice[out_off]);
            let in_chunk = (txin_u >> TXIN_CHUNK_SHIFT) as usize;
            let in_off = (txin_u & in_mask) as u32;
            rec8[0..4].copy_from_slice(&in_off.to_le_bytes());
            rec8[4..8].copy_from_slice(&ti.to_le_bytes());
            in_by_in_writers[in_chunk].write_all(&rec8)
        })?;
        remove_if_exists(&in_path)?;

        // Resolve live address UTXOs whose output lives in this chunk.
        let utxo_path = tmp.path().join(format!("utxo_by_out_{c:02}.spool"));
        stream_fixed_records(&utxo_path, 8, &mut read_buf, |rec| {
            let seq = u32::from_le_bytes(rec[0..4].try_into().unwrap()) as usize;
            let out_off = u32::from_le_bytes(rec[4..8].try_into().unwrap()) as usize;
            utxo_ti[seq] = u32::from(slice[out_off]);
            Ok(())
        })?;
        remove_if_exists(&utxo_path)?;
    }

    debug_assert_eq!(op_return_n as usize, lengths.op_return_output_index.to_usize());
    debug_assert_eq!(p2ms_n as usize, lengths.p2ms_output_index.to_usize());
    debug_assert_eq!(empty_n as usize, lengths.empty_script_output_index.to_usize());
    debug_assert_eq!(unknown_n as usize, lengths.unknown_script_output_index.to_usize());

    for w in &mut in_by_in_writers {
        w.flush()?;
    }
    drop(in_by_in_writers);
    info!(
        "Deferred h2i Pass 2C-3: wrote outputs.type_index + resolved inputs/UTXOs in {:.2?}",
        t2c3.elapsed()
    );

    // --- Pass 2C-4: Assemble inputs.type_index ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2c4 = Instant::now();
    {
        let _lock = exit.lock();
        vecs.inputs.type_index.truncate_if_needed_at(0)?;
    }
    for k in 0..num_in_chunks {
        if exit.is_shutting_down() {
            return Ok(None);
        }
        let chunk_start = k << TXIN_CHUNK_SHIFT;
        let chunk_end = ((k + 1) << TXIN_CHUNK_SHIFT).min(total_inputs);
        let chunk_len = chunk_end - chunk_start;
        let mut buf = vec![TypeIndex::COINBASE; chunk_len];

        let path = tmp.path().join(format!("in_by_in_{k:02}.spool"));
        stream_fixed_records(&path, 8, &mut read_buf, |rec| {
            let off = u32::from_le_bytes(rec[0..4].try_into().unwrap()) as usize;
            let ti = u32::from_le_bytes(rec[4..8].try_into().unwrap());
            buf[off] = TypeIndex::from(ti);
            Ok(())
        })?;
        remove_if_exists(&path)?;

        for ti in buf {
            vecs.inputs.type_index.push(ti);
        }
        if exit.is_shutting_down() {
            return Ok(None);
        }
        {
            let _lock = exit.lock();
            vecs.inputs.type_index.write()?;
        }
    }
    info!(
        "Deferred h2i Pass 2C-4: wrote inputs.type_index ({total_inputs} rows) in {:.2?}",
        t2c4.elapsed()
    );

    // --- Pass 2C-5: Patch live utxos in-place via bottom-level bulk ingestion ---
    if exit.is_shutting_down() {
        return Ok(None);
    }
    let t2c5 = Instant::now();
    {
        let mut ing = stores.utxos().entries.start_bulk_ingestion()?;
        let mut seq = 0usize;
        for (patched, item) in stores.utxos().entries.range::<UtxoKey>(..).enumerate() {
            if (patched & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                return Ok(None);
            }
            let (key, mut utxo) = item?;
            if utxo.output_type().is_addr() {
                utxo.set_type_index(TypeIndex::from(utxo_ti[seq]));
                seq += 1;
            }
            ing.write(key, utxo)?;
        }
        debug_assert_eq!(seq, utxo_ti.len());
        if exit.is_shutting_down() {
            return Ok(None);
        }
        let _lock = exit.lock();
        ing.finish()?;
    }
    drop(utxo_ti);
    info!(
        "Deferred h2i Pass 2C-5: patched live utxos ({live_addr_utxos} addr UTXOs) in {:.2?}; total Pass 2 = {:.2?}",
        t2c5.elapsed(),
        total_start.elapsed()
    );

    Ok(Some(final_lengths))
}

fn push_first_txout<I: VecIndex>(
    v: &mut PcoVec<I, TxOutIndex>,
    txout: u64,
    exit: &Exit,
) -> Result<bool> {
    const FIRST_TXOUT_FLUSH_ROWS: usize = 1 << 20;
    v.push(TxOutIndex::from(txout));
    if v.pushed_len() >= FIRST_TXOUT_FLUSH_ROWS {
        if exit.is_shutting_down() {
            return Ok(false);
        }
        let _lock = exit.lock();
        v.write()?;
    }
    Ok(true)
}

fn truncate_addr_first_indexes(vecs: &mut Vecs) -> Result<()> {
    vecs.addrs.p2pk65.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2pk33.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2pkh.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2sh.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2wpkh.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2wsh.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2tr.first_index.truncate_if_needed_at(0)?;
    vecs.addrs.p2a.first_index.truncate_if_needed_at(0)?;
    Ok(())
}

fn push_addr_first_indexes(vecs: &mut Vecs, next_ti: &[u32; 8]) {
    vecs.addrs.p2pk65.first_index.push(next_ti[0].into());
    vecs.addrs.p2pk33.first_index.push(next_ti[1].into());
    vecs.addrs.p2pkh.first_index.push(next_ti[2].into());
    vecs.addrs.p2sh.first_index.push(next_ti[3].into());
    vecs.addrs.p2wpkh.first_index.push(next_ti[4].into());
    vecs.addrs.p2wsh.first_index.push(next_ti[5].into());
    vecs.addrs.p2tr.first_index.push(next_ti[6].into());
    vecs.addrs.p2a.first_index.push(next_ti[7].into());
}

fn lengths_with_addrs(lengths: &Lengths, next_ti: &[u32; 8]) -> Lengths {
    let mut out = *lengths;
    out.p2pk65_addr_index = (next_ti[0] as usize).into();
    out.p2pk33_addr_index = (next_ti[1] as usize).into();
    out.p2pkh_addr_index = (next_ti[2] as usize).into();
    out.p2sh_addr_index = (next_ti[3] as usize).into();
    out.p2wpkh_addr_index = (next_ti[4] as usize).into();
    out.p2wsh_addr_index = (next_ti[5] as usize).into();
    out.p2tr_addr_index = (next_ti[6] as usize).into();
    out.p2a_addr_index = (next_ti[7] as usize).into();
    out
}

fn assemble_one_addr_bytes<I, B>(
    vec: &mut BytesVec<I, B>,
    at: usize,
    total_addrs: usize,
    chunk_addrs: usize,
    tmp_dir: &Path,
    exit: &Exit,
) -> Result<bool>
where
    I: VecIndex,
    B: vecdb::BytesVecValue + Clone + for<'a> From<&'a [u8]>,
{
    if exit.is_shutting_down() {
        return Ok(false);
    }
    {
        let _lock = exit.lock();
        vec.truncate_if_needed_at(0)?;
    }
    let plen = payload_len(at as u8);
    let rec_size = 4 + plen;
    let n_chunks = total_addrs.div_ceil(chunk_addrs);
    let mut read_buf = vec![0u8; 1024 * 1024];
    let zero_bytes = [0u8; 65];
    let zero_val = B::from(&zero_bytes[..plen]);

    for c in 0..n_chunks {
        if exit.is_shutting_down() {
            return Ok(false);
        }
        let start = c * chunk_addrs;
        let end = ((c + 1) * chunk_addrs).min(total_addrs);
        let len = end - start;
        let mut slice = vec![zero_val.clone(); len];

        let path = tmp_dir.join(format!("addr_bytes_{at}_{c:02}.spool"));
        stream_fixed_records(&path, rec_size, &mut read_buf, |rec| {
            let local_ti = u32::from_le_bytes(rec[0..4].try_into().unwrap()) as usize;
            slice[local_ti] = B::from(&rec[4..rec_size]);
            Ok(())
        })?;
        remove_if_exists(&path)?;

        for v in slice {
            vec.push(v);
        }
        if exit.is_shutting_down() {
            return Ok(false);
        }
        {
            let _lock = exit.lock();
            vec.write()?;
        }
    }
    Ok(true)
}

fn assemble_all_addr_bytes(
    vecs: &mut Vecs,
    next_ti: &[u32; 8],
    chunk_addrs: &[usize; 8],
    tmp_dir: &Path,
    exit: &Exit,
) -> Result<bool> {
    if !assemble_one_addr_bytes(&mut vecs.addrs.p2pk65.bytes, 0, next_ti[0] as usize, chunk_addrs[0], tmp_dir, exit)? {
        return Ok(false);
    }
    if !assemble_one_addr_bytes(&mut vecs.addrs.p2pk33.bytes, 1, next_ti[1] as usize, chunk_addrs[1], tmp_dir, exit)? {
        return Ok(false);
    }
    if !assemble_one_addr_bytes(&mut vecs.addrs.p2tr.bytes, 6, next_ti[6] as usize, chunk_addrs[6], tmp_dir, exit)? {
        return Ok(false);
    }
    assemble_one_addr_bytes(&mut vecs.addrs.p2a.bytes, 7, next_ti[7] as usize, chunk_addrs[7], tmp_dir, exit)
}
