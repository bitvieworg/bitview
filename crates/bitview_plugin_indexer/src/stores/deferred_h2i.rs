use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    mem,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    },
    thread,
    time::Instant,
};

use bitview_primitives::{AddrHash, AddrTypeId, ByAddrType, TxOutIndex, TypeIndex};
use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_store::set_nocache;
use bitview_primitives::{AddressBytes, OutputType};
use crossbeam_channel::{Sender, bounded};
use rayon::prelude::*;
#[cfg(debug_assertions)]
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{AnyStoredVec, BytesVec, PcoVec, ReadableVec, VecIndex, WritableVec};

use super::{
    Stores, UtxoKey,
    bulk::{
        A2uSpooler, TempDirGuard, collect_big_txs, frozen_height, open_nocache_rw,
        remove_if_exists, stream_fixed_records,
    },
    radix_h2i::{self, RadixH2i, RadixH2iWriter},
};
use crate::{Lengths, Vecs};

const PARTITIONS: usize = 128;
const PARTITION_SHIFT: u32 = 57; // top 7 bits of AddrHash -> exact MSB radix order
const SPOOL_BUF_BYTES: usize = 64 * 1024; // 128 × 64 KiB = 8 MiB aligned F_NOCACHE write buffers
const SPOOL_READ_CHUNK: usize = 1024 * 1024; // 1 MiB aligned F_NOCACHE read chunks
const MAX_SPOOL_REC: usize = 13 + 65;
const MERGE_BUF_BYTES: usize = 64 * 1024; // 128 × 64 KiB = 8 MiB read + 8 MiB write in Pass 2-Merge
const FIRST_TXOUT_BATCH_ROWS: usize = 1 << 19; // 524,288 × 8 B = 4 MiB async PCO flush batch
const DELTA_BLOCK_BYTES: usize = 64 * 1024; // 4 KiB-aligned self-contained delta-varint blocks
const DELTA_HDR_BYTES: usize = 12; // [block_bytes: u32][payload_len: u32][count: u32]
const ADDR_BYTES_STAGE_BYTES: usize = 64 * 1024;
const EXIT_CHECK_MASK: usize = (1 << 18) - 1;
const TXOUT_CHUNK_SHIFT: u32 = 27; // 2^27 = 134,217,728 outputs -> 512 MiB per TypeIndex chunk
const TXIN_CHUNK_SHIFT: u32 = 27; // 2^27 = 134,217,728 inputs -> 512 MiB per TypeIndex chunk
const ADDR_BYTES_CHUNK_TARGET: usize = 1024 * 1024 * 1024; // <= 1.0 GiB RAM per addrs.*.bytes chunk
const PASS2A_WORKERS: usize = 8; // 8 x ~146 MB = ~1.17 GB hash sets in Pass 2A
const PASS2B_WORKERS: usize = 5; // wave width keeping Pass 2B peak RAM <= 6.0 GB
const PASS2C2_WORKERS: usize = 7; // 7 parallel inputs.txout_index workers + 1 main-thread UTXO scan
const PASS2C3_WORKERS: usize = 3; // 3 chunk workers + 1 ordered writer; 4 x 512 MiB = 2.0 GiB pool
const PASS2C4_WORKERS: usize = 2; // 2 scatter workers + 1 ordered PCO encoder; 3 x 512 MiB = 1.5 GiB pool
const PCO_WRITE_BATCH: usize = 1 << 24; // 16,777,216 x 4 B = 64 MiB (512 PCO PageBlocks) per write
const RECENT_MAINNET_BITS: u32 = 26; // 67.1M x 8 B = 512 MiB exact recent-addr cache
const RECENT_SMALL_BITS: u32 = 16; // 64K x 8 B = 512 KiB for small/regtest syncs
const RECENT_LARGE_BACKLOG: u32 = 100_000;
const EXHAUSTED_KEY: u64 = u64::MAX;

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
    (1u64 << 63) | ((at as u64) << PARTITION_SHIFT) | (addr_hash & ((1u64 << PARTITION_SHIFT) - 1))
}

fn fast_range(key: u64, cap: usize) -> usize {
    let h = key.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ((u128::from(h) * (cap as u128)) >> 64) as usize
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

#[cold]
fn push_uvarint64_slow(mut v: u64, buf: &mut Vec<u8>) {
    while v >= 0x80 {
        buf.push((v as u8) | 0x80);
        v >>= 7;
    }
    buf.push(v as u8);
}

#[cold]
fn decode_uvarint64_slow(data: &[u8], pos: &mut usize) -> io::Result<u64> {
    let mut v = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= data.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated uvarint64 in delta spool block",
            ));
        }
        let b = data[*pos];
        *pos += 1;
        if shift == 63 && b > 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "uvarint64 overflow in delta spool block",
            ));
        }
        v |= u64::from(b & 0x7f) << shift;
        if b < 0x80 {
            return Ok(v);
        }
        shift += 7;
        if shift >= 64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "uvarint64 overflow in delta spool block",
            ));
        }
    }
}

fn park_if_shutdown(exit: &Exit, tmp: &mut Option<TempDirGuard>) -> bool {
    if exit.is_shutting_down() {
        tmp.take();
        exit.park_if_shutting_down();
        return true;
    }
    false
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

/// 128-way radix-partitioned spool written sequentially during Stage 1 (`h2i_deferred == true`).
///
/// Each partition `p = (addr_hash >> 57)` holds records in strict ascending `txout_index` order.
/// Flushed atomically alongside `stores/lengths` via `h2i_spool_lens.dat` for clean Ctrl+C resume.
pub(crate) struct DeferredH2iSpool {
    stores_dir: PathBuf,
    files: Vec<File>,
    bufs: Vec<Vec<u8>>,
    lens: [u64; PARTITIONS],
    recent: ExactRecentAddrSet,
}

impl DeferredH2iSpool {
    fn spool_path(stores_dir: &Path, p: usize) -> PathBuf {
        stores_dir.join(format!("h2i_p{p:03}.spool"))
    }

    fn lens_path(stores_dir: &Path) -> PathBuf {
        stores_dir.join("h2i_spool_lens.dat")
    }

    /// Whether every partition spool recorded at `committed` is present and at least its
    /// checkpointed length (turns a partition-count change or missing/truncated spool into a
    /// clean genesis reset).
    pub(super) fn has_intact_spools(stores_dir: &Path, committed: &Lengths) -> Result<bool> {
        if committed.height.is_zero() {
            return Ok(true);
        }
        let bytes = match fs::read(Self::lens_path(stores_dir)) {
            Ok(b) => b,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Ok(committed.txout_index.to_usize() == 0);
            }
            Err(err) => return Err(err.into()),
        };
        if bytes.len() != PARTITIONS * 8 {
            return Ok(false);
        }
        for (p, chunk) in bytes.as_chunks::<8>().0.iter().enumerate() {
            let saved_len = u64::from_le_bytes(*chunk);
            if saved_len == 0 {
                continue;
            }
            match fs::metadata(Self::spool_path(stores_dir, p)) {
                Ok(meta) if meta.len() >= saved_len => {}
                Ok(_) => return Ok(false),
                Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(false),
                Err(err) => return Err(err.into()),
            }
        }
        Ok(true)
    }

    pub(super) fn open_resumed(stores_dir: &Path, remaining: u32) -> Result<Self> {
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
            bufs.push(Vec::with_capacity(SPOOL_BUF_BYTES + 128));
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
        buf.extend_from_slice(&h.to_le_bytes());
        buf.extend_from_slice(&meta);
        if has_bytes {
            let payload = AddressBytes::script_payload(script, output_type)
                .expect("valid address script payload");
            debug_assert_eq!(payload.len(), payload_len(at));
            buf.extend_from_slice(payload);
        }
        if buf.len() >= SPOOL_BUF_BYTES {
            // Keep F_NOCACHE writes ending on 4 KiB boundaries to avoid APFS RMWs.
            let aligned_end = (self.lens[p] + buf.len() as u64) & !4095;
            let flush_len = (aligned_end - self.lens[p]) as usize;
            self.files[p].write_all(&buf[..flush_len])?;
            self.lens[p] = aligned_end;
            let rem = buf.len() - flush_len;
            buf.copy_within(flush_len.., 0);
            buf.truncate(rem);
        }
        Ok(())
    }

    pub(super) fn flush_and_save_lens(&mut self) -> Result<()> {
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

/// Reusable open-addressed set of packed 64-bit partition keys (`0` = empty) using Lemire
/// fast-range indexing to eliminate power-of-2 doubling cliffs.
struct PartKeySet {
    keys: Vec<u64>,
    cap: usize,
    len: usize,
    grow_at: usize,
}

impl PartKeySet {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            cap: 0,
            len: 0,
            grow_at: 0,
        }
    }

    fn reset_for(&mut self, expected: usize) {
        let cap = (expected.saturating_mul(100) / 72)
            .max(1024)
            .next_multiple_of(8);
        if self.keys.len() < cap {
            self.keys = Vec::new();
            self.keys = vec![0u64; cap];
        } else {
            self.keys[..cap].fill(0);
        }
        self.cap = cap;
        self.len = 0;
        self.grow_at = (cap * 80) / 100;
    }
    fn insert(&mut self, key: u64) -> bool {
        debug_assert_ne!(key, 0);
        if self.len >= self.grow_at {
            self.grow();
        }
        let cap = self.cap;
        let keys = &mut self.keys[..cap];
        let mut slot = fast_range(key, cap);
        loop {
            let cur = keys[slot];
            if cur == 0 {
                keys[slot] = key;
                self.len += 1;
                return true;
            }
            if cur == key {
                return false;
            }
            slot += 1;
            if slot == cap {
                slot = 0;
            }
        }
    }

    fn grow(&mut self) {
        let new_cap = (self.cap + (self.cap >> 1)).max(1024).next_multiple_of(8);
        let mut new_keys = vec![0u64; new_cap];
        for &k in &self.keys[..self.cap] {
            if k != 0 {
                let mut slot = fast_range(k, new_cap);
                while new_keys[slot] != 0 {
                    slot += 1;
                    if slot == new_cap {
                        slot = 0;
                    }
                }
                new_keys[slot] = k;
            }
        }
        self.keys = new_keys;
        self.cap = new_cap;
        self.grow_at = (new_cap * 80) / 100;
    }
}

/// Reusable open-addressed map `packed_key -> u32 TypeIndex` (`0` key = empty) using Lemire
/// fast-range exact sizing from known `uniq_counts[p]`. Fused `(u64, u32)` (16 B) keeps key and
/// value in the same cache line so each probe incurs 1 DRAM miss instead of 2.
struct PartKeyMap {
    entries: Vec<(u64, u32)>,
    cap: usize,
}

impl PartKeyMap {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            cap: 0,
        }
    }

    fn reset_for(&mut self, exact_unique: usize) {
        let cap = (exact_unique.saturating_mul(100) / 72)
            .max(1024)
            .next_multiple_of(8);
        if self.entries.len() < cap {
            self.entries = Vec::new();
            self.entries = vec![(0, 0); cap];
        } else {
            self.entries[..cap].fill((0, 0));
        }
        self.cap = cap;
    }

    /// Looks up `key`; if absent, inserts `on_new()` and returns `(ti, true)`, else `(existing, false)`.
    fn get_or_insert(&mut self, key: u64, on_new: impl FnOnce() -> u32) -> (u32, bool) {
        debug_assert_ne!(key, 0);
        let cap = self.cap;
        let entries = &mut self.entries[..cap];
        let mut slot = fast_range(key, cap);
        loop {
            let (k, v) = &mut entries[slot];
            if *k == 0 {
                let val = on_new();
                *k = key;
                *v = val;
                return (val, true);
            }
            if *k == key {
                return (*v, false);
            }
            slot += 1;
            if slot == cap {
                slot = 0;
            }
        }
    }
}

/// 12-byte packed `(addr_hash, type_index)` without trailing 4-byte alignment padding, saving 25%
/// RAM and sort bandwidth over `(u64, u32)`.
#[derive(Clone, Copy)]
#[repr(C)]
struct RadixEntry {
    hash_lo: u32,
    hash_hi: u32,
    ti: u32,
}

impl RadixEntry {
    const fn new(addr_hash: u64, ti: u32) -> Self {
        Self {
            hash_lo: addr_hash as u32,
            hash_hi: (addr_hash >> 32) as u32,
            ti,
        }
    }

    const fn hash(self) -> u64 {
        (self.hash_lo as u64) | ((self.hash_hi as u64) << 32)
    }
}

type SpoolRecord<'a> = (u64, u64, u8, Option<&'a [u8]>);

fn refill_aligned(
    file: &mut File,
    buf: &mut [u8],
    pos: &mut usize,
    filled: &mut usize,
    chunk: usize,
    eof: &mut bool,
) -> io::Result<()> {
    let rem = *filled - *pos;
    if rem > 0 {
        buf.copy_within(*pos..*filled, 0);
    }
    *pos = 0;
    *filled = rem;
    let mut target = chunk;
    while target > 0 {
        match file.read(&mut buf[*filled..*filled + target]) {
            Ok(0) => {
                *eof = true;
                break;
            }
            Ok(n) => {
                *filled += n;
                target -= n;
            }
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

/// Direct slice-backed reader for `h2i_p{p:03}.spool` files with 4 KiB-aligned 1 MiB `F_NOCACHE`
/// refills and zero per-record copies.
struct SpoolReader {
    file: Option<File>,
    buf: Vec<u8>,
    pos: usize,
    filled: usize,
    eof: bool,
}

impl SpoolReader {
    fn new() -> Self {
        Self {
            file: None,
            buf: vec![0u8; MAX_SPOOL_REC + SPOOL_READ_CHUNK],
            pos: 0,
            filled: 0,
            eof: true,
        }
    }

    fn reset(&mut self, path: &Path) -> io::Result<()> {
        let file = File::open(path)?;
        set_nocache(&file);
        self.file = Some(file);
        self.pos = 0;
        self.filled = 0;
        self.eof = false;
        Ok(())
    }

    fn close(&mut self) {
        self.file = None;
        self.pos = 0;
        self.filled = 0;
        self.eof = true;
    }

    #[cold]
    fn refill(&mut self) -> io::Result<()> {
        let file = self.file.as_mut().expect("opened spool file");
        refill_aligned(
            file,
            &mut self.buf,
            &mut self.pos,
            &mut self.filled,
            SPOOL_READ_CHUNK,
            &mut self.eof,
        )
    }

    fn next_record(&mut self) -> io::Result<Option<SpoolRecord<'_>>> {
        if self.filled - self.pos < MAX_SPOOL_REC && !self.eof {
            self.refill()?;
        }
        let avail = self.filled - self.pos;
        if avail == 0 {
            return Ok(None);
        }
        if avail < 13 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated deferred h2i spool header",
            ));
        }
        let p = self.pos;
        let addr_hash = u64::from_le_bytes(self.buf[p..p + 8].try_into().unwrap());
        let (txout_index, at, has_bytes) =
            unpack_occ_meta(self.buf[p + 8..p + 13].try_into().unwrap());
        if has_bytes {
            let plen = payload_len(at);
            if avail < 13 + plen {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated deferred h2i spool payload",
                ));
            }
            self.pos = p + 13 + plen;
            Ok(Some((
                addr_hash,
                txout_index,
                at,
                Some(&self.buf[p + 13..p + 13 + plen]),
            )))
        } else {
            self.pos = p + 13;
            Ok(Some((addr_hash, txout_index, at, None)))
        }
    }
}

/// Slice-backed uvarint reader for Pass 2-Merge (`uniq_p{p:03}.spool`) with 4 KiB-aligned refills
/// and 1/2-byte inline fast paths.
struct VarintReader {
    file: File,
    buf: Vec<u8>,
    pos: usize,
    filled: usize,
    eof: bool,
}

impl VarintReader {
    fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        set_nocache(&file);
        Ok(Self {
            file,
            buf: vec![0u8; 16 + MERGE_BUF_BYTES],
            pos: 0,
            filled: 0,
            eof: false,
        })
    }

    #[cold]
    fn refill(&mut self) -> io::Result<()> {
        refill_aligned(
            &mut self.file,
            &mut self.buf,
            &mut self.pos,
            &mut self.filled,
            MERGE_BUF_BYTES,
            &mut self.eof,
        )
    }

    fn next_uvarint(&mut self) -> io::Result<Option<u64>> {
        if self.filled - self.pos < 10 && !self.eof {
            self.refill()?;
        }
        if self.pos >= self.filled {
            return Ok(None);
        }
        let b0 = self.buf[self.pos];
        if b0 < 0x80 {
            self.pos += 1;
            return Ok(Some(u64::from(b0)));
        }
        if self.pos + 1 < self.filled {
            let b1 = self.buf[self.pos + 1];
            if b1 < 0x80 {
                self.pos += 2;
                return Ok(Some(u64::from(b0 & 0x7f) | (u64::from(b1) << 7)));
            }
        }
        self.next_uvarint_slow()
    }

    #[cold]
    fn next_uvarint_slow(&mut self) -> io::Result<Option<u64>> {
        let mut v = 0u64;
        let mut shift = 0u32;
        loop {
            if self.pos >= self.filled {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated uvarint in deferred h2i spool",
                ));
            }
            let b = self.buf[self.pos];
            self.pos += 1;
            v |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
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

/// 4 KiB-aligned 64 KiB buffered writer for `ti_p{p:03}.spool` (`u32` TypeIndexes).
struct FastU32Writer {
    file: File,
    buf: Vec<u8>,
}

impl FastU32Writer {
    fn create(path: &Path) -> io::Result<Self> {
        Ok(Self {
            file: open_nocache_rw(path)?,
            buf: Vec::with_capacity(MERGE_BUF_BYTES),
        })
    }

    fn push(&mut self, v: u32) -> io::Result<()> {
        if self.buf.len() >= MERGE_BUF_BYTES {
            self.flush()?;
        }
        self.buf.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }

    #[cold]
    fn flush(&mut self) -> io::Result<()> {
        if !self.buf.is_empty() {
            self.file.write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }
}

const fn pack_merge_key(txout: u64, at: u8, p: usize) -> u64 {
    debug_assert!(txout < (1u64 << 36));
    debug_assert!(at < 8);
    debug_assert!(p < PARTITIONS);
    (txout << 10) | ((at as u64) << 7) | (p as u64)
}

/// 128-leaf Knuth loser tree merging sorted partition streams in exact `(txout, at, p)` order.
struct LoserTree {
    keys: [u64; PARTITIONS],
    /// `tree[0]` holds the overall winner; `tree[1..PARTITIONS]` hold the loser at each internal node.
    tree: [usize; PARTITIONS],
}

impl LoserTree {
    fn new(keys: [u64; PARTITIONS]) -> Self {
        const { assert!(PARTITIONS.is_power_of_two()) };
        let mut tree = [0usize; PARTITIONS];
        let mut winners = [0usize; PARTITIONS];
        for n in (1..PARTITIONS).rev() {
            let left = if n * 2 >= PARTITIONS {
                n * 2 - PARTITIONS
            } else {
                winners[n * 2]
            };
            let right = if n * 2 + 1 >= PARTITIONS {
                n * 2 + 1 - PARTITIONS
            } else {
                winners[n * 2 + 1]
            };
            if keys[left] <= keys[right] {
                winners[n] = left;
                tree[n] = right;
            } else {
                winners[n] = right;
                tree[n] = left;
            }
        }
        tree[0] = winners[1];
        Self { keys, tree }
    }

    fn peek(&self) -> Option<(u64, u8, usize)> {
        let p = self.tree[0];
        let key = self.keys[p];
        if key == EXHAUSTED_KEY {
            return None;
        }
        Some((key >> 10, ((key >> 7) & 7) as u8, p))
    }

    fn replace_winner(&mut self, new_key: u64) {
        let mut winner = self.tree[0];
        self.keys[winner] = new_key;
        let mut winner_key = new_key;
        let mut node = (winner + PARTITIONS) >> 1;
        while node > 0 {
            let challenger = self.tree[node];
            let challenger_key = self.keys[challenger];
            if challenger_key < winner_key {
                self.tree[node] = winner;
                winner = challenger;
                winner_key = challenger_key;
            }
            node >>= 1;
        }
        self.tree[0] = winner;
    }
}

/// Self-contained 4 KiB-aligned delta-varint block buffer for `(key: u64, val: u32)` chunk spools
/// (`out_ti`, `in_by_out`, `utxo_by_out`, `in_by_in`).
///
/// Within each block `key` is non-decreasing (`delta = key - prev_key`), allowing parallel workers
/// to append whole aligned blocks under a brief `Mutex<File>` while cutting spool volume ~40-45%.
/// A non-monotonic key flushes the current block first so every block stays self-contained.
struct DeltaBlockBuf {
    buf: Vec<u8>,
    count: u32,
    prev_key: u64,
}

impl DeltaBlockBuf {
    fn new() -> Self {
        let mut buf = Vec::with_capacity(DELTA_BLOCK_BYTES);
        buf.resize(DELTA_HDR_BYTES, 0);
        Self {
            buf,
            count: 0,
            prev_key: 0,
        }
    }

    fn push(&mut self, key: u64, val: u32, file: &Mutex<File>) -> io::Result<()> {
        if self.buf.len() + 14 > DELTA_BLOCK_BYTES || (self.count > 0 && key < self.prev_key) {
            self.flush(file)?;
        }
        let delta = if self.count == 0 {
            key
        } else {
            key - self.prev_key
        };
        self.prev_key = key;
        if delta < 0x80 {
            self.buf.push(delta as u8);
        } else if delta < 0x4000 {
            self.buf.push((delta as u8) | 0x80);
            self.buf.push((delta >> 7) as u8);
        } else {
            push_uvarint64_slow(delta, &mut self.buf);
        }
        self.buf.extend_from_slice(&val.to_le_bytes());
        self.count += 1;
        Ok(())
    }

    #[cold]
    fn flush(&mut self, file: &Mutex<File>) -> io::Result<()> {
        if self.count == 0 {
            return Ok(());
        }
        let payload_len = (self.buf.len() - DELTA_HDR_BYTES) as u32;
        let block_bytes = self.buf.len().next_multiple_of(4096);
        self.buf.resize(block_bytes, 0);
        self.buf[0..4].copy_from_slice(&(block_bytes as u32).to_le_bytes());
        self.buf[4..8].copy_from_slice(&payload_len.to_le_bytes());
        self.buf[8..12].copy_from_slice(&self.count.to_le_bytes());
        file.lock().unwrap().write_all(&self.buf)?;
        self.buf.clear();
        self.buf.resize(DELTA_HDR_BYTES, 0);
        self.count = 0;
        self.prev_key = 0;
        Ok(())
    }
}

/// Worker-local staging buffer for fixed-size `(local_ti: u32, payload)` records appended to
/// `addr_bytes_{at}_{c:02}.spool` under a brief `Mutex<File>`.
struct AddrBytesStageBuf {
    buf: Vec<u8>,
    cap: usize,
}

impl AddrBytesStageBuf {
    fn new(rec_size: usize) -> Self {
        let cap = (ADDR_BYTES_STAGE_BYTES / rec_size).max(1) * rec_size;
        Self {
            buf: Vec::with_capacity(cap),
            cap,
        }
    }

    fn push(&mut self, local_ti: u32, payload: &[u8], file: &Mutex<File>) -> io::Result<()> {
        if self.buf.len() == self.cap {
            self.flush(file)?;
        }
        self.buf.extend_from_slice(&local_ti.to_le_bytes());
        self.buf.extend_from_slice(payload);
        Ok(())
    }

    #[cold]
    fn flush(&mut self, file: &Mutex<File>) -> io::Result<()> {
        if !self.buf.is_empty() {
            file.lock().unwrap().write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }
}

fn read_ti_list(
    path: &Path,
    expected_count: usize,
    chunk_buf: &mut [u8],
    out: &mut Vec<u32>,
) -> io::Result<()> {
    out.clear();
    out.reserve(expected_count);
    let mut file = File::open(path)?;
    set_nocache(&file);
    let mut remaining = expected_count * 4;
    let step = (chunk_buf.len() / 4) * 4;
    while remaining > 0 {
        let to_read = remaining.min(step);
        file.read_exact(&mut chunk_buf[..to_read])?;
        for rec in chunk_buf[..to_read].as_chunks::<4>().0 {
            out.push(u32::from_le_bytes(*rec));
        }
        remaining -= to_read;
    }
    debug_assert_eq!(out.len(), expected_count);
    Ok(())
}

#[derive(Default)]
struct Part2bResult {
    radix_entries: [Vec<RadixEntry>; 8],
    live_h2i: [Vec<(u64, u32)>; 8],
}

struct Pass2bCtx<'a> {
    stores_dir: &'a Path,
    tmp_dir: &'a Path,
    uniq_counts: &'a [usize; PARTITIONS],
    part_at_counts: &'a [[usize; 8]; PARTITIONS],
    frozen_addr_counts: &'a [u32; 8],
    addr_chunk_addrs: &'a [usize; 8],
    out_mask: u64,
    out_ti_files: &'a [Mutex<File>],
    addr_bytes_files: &'a [Vec<Mutex<File>>],
    exit: &'a Exit,
}

struct Pass2bWorker {
    part_map: PartKeyMap,
    ti_list: Vec<u32>,
    ti_chunk_buf: Vec<u8>,
    reader: SpoolReader,
    out_bufs: Vec<DeltaBlockBuf>,
    addr_bufs: [Vec<AddrBytesStageBuf>; 8],
}

impl Pass2bWorker {
    fn new(
        max_uniq: usize,
        num_out_chunks: usize,
        addr_bytes_files: &[Vec<Mutex<File>>],
    ) -> Self {
        let mut part_map = PartKeyMap::new();
        if max_uniq > 0 {
            part_map.reset_for(max_uniq);
        }
        Self {
            part_map,
            ti_list: Vec::with_capacity(max_uniq),
            ti_chunk_buf: vec![0u8; 256 * 1024],
            reader: SpoolReader::new(),
            out_bufs: (0..num_out_chunks).map(|_| DeltaBlockBuf::new()).collect(),
            addr_bufs: std::array::from_fn(|at| {
                let rec_size = 4 + payload_len(at as u8);
                (0..addr_bytes_files[at].len())
                    .map(|_| AddrBytesStageBuf::new(rec_size))
                    .collect()
            }),
        }
    }

    fn process(&mut self, p: usize, ctx: &Pass2bCtx<'_>) -> Result<Option<Part2bResult>> {
        let u_count = ctx.uniq_counts[p];
        let ti_path = ctx.tmp_dir.join(format!("ti_p{p:03}.spool"));
        if u_count == 0 {
            remove_if_exists(&ti_path)?;
            return Ok(Some(Part2bResult::default()));
        }

        read_ti_list(&ti_path, u_count, &mut self.ti_chunk_buf, &mut self.ti_list)?;
        remove_if_exists(&ti_path)?;

        self.part_map.reset_for(u_count);
        let mut radix_entries: [Vec<RadixEntry>; 8] =
            std::array::from_fn(|at| Vec::with_capacity(ctx.part_at_counts[p][at]));
        let mut live_h2i: [Vec<(u64, u32)>; 8] = Default::default();

        let spool_path = DeferredH2iSpool::spool_path(ctx.stores_dir, p);
        self.reader.reset(&spool_path)?;
        let mut uniq_idx = 0usize;
        let mut seen = 0usize;

        while let Some((addr_hash, txout_index, at, payload)) = self.reader.next_record()? {
            if (seen & EXIT_CHECK_MASK) == 0 && ctx.exit.is_shutting_down() {
                return Ok(None);
            }
            seen += 1;
            let key = pack_part_key(at, addr_hash);
            let (ti, is_new) = self.part_map.get_or_insert(key, || {
                let v = self.ti_list[uniq_idx];
                uniq_idx += 1;
                v
            });
            if is_new {
                let at_usize = at as usize;
                if ti < ctx.frozen_addr_counts[at_usize] {
                    radix_entries[at_usize].push(RadixEntry::new(addr_hash, ti));
                } else {
                    live_h2i[at_usize].push((addr_hash, ti));
                }
                if KEEPS_BYTES[at_usize] {
                    let bytes = payload.expect("first occurrence carries payload bytes");
                    let chunk_sz = ctx.addr_chunk_addrs[at_usize];
                    let chunk_idx = (ti as usize) / chunk_sz;
                    let local_ti = ((ti as usize) - chunk_idx * chunk_sz) as u32;
                    self.addr_bufs[at_usize][chunk_idx].push(
                        local_ti,
                        bytes,
                        &ctx.addr_bytes_files[at_usize][chunk_idx],
                    )?;
                }
            }
            let out_chunk = (txout_index >> TXOUT_CHUNK_SHIFT) as usize;
            let out_off = txout_index & ctx.out_mask;
            debug_assert!(
                self.out_bufs[out_chunk].count == 0 || out_off > self.out_bufs[out_chunk].prev_key
            );
            self.out_bufs[out_chunk].push(out_off, ti, &ctx.out_ti_files[out_chunk])?;
        }
        debug_assert_eq!(uniq_idx, u_count);
        self.reader.close();

        for (c, ob) in self.out_bufs.iter_mut().enumerate() {
            ob.flush(&ctx.out_ti_files[c])?;
        }
        for (at, bufs) in self.addr_bufs.iter_mut().enumerate() {
            for (c, ab) in bufs.iter_mut().enumerate() {
                ab.flush(&ctx.addr_bytes_files[at][c])?;
            }
        }

        for entries in &mut radix_entries {
            if !entries.is_empty() {
                entries.par_sort_unstable_by_key(|e| e.hash());
                if cfg!(debug_assertions) {
                    for pair in entries.windows(2) {
                        if pair[0].hash() == pair[1].hash() {
                            return Err(Error::Internal(
                                "Address hash collision in deferred h2i",
                            ));
                        }
                    }
                }
            }
        }

        Ok(Some(Part2bResult {
            radix_entries,
            live_h2i,
        }))
    }
}

fn write_pass2b_results(
    radix_writers: &mut [Option<RadixH2iWriter>],
    all_live_h2i: &mut [Vec<(u64, u32)>; 8],
    batch: Vec<Part2bResult>,
    exit: &Exit,
) -> Result<()> {
    for item in batch {
        if exit.is_shutting_down() {
            return Ok(());
        }
        for at in 0..8 {
            if !item.radix_entries[at].is_empty()
                && let Some(rw) = radix_writers[at].as_mut()
            {
                rw.write_sorted_chunk(item.radix_entries[at].iter().map(|e| (e.hash(), e.ti)))?;
            }
            if !item.live_h2i[at].is_empty() {
                all_live_h2i[at].extend_from_slice(&item.live_h2i[at]);
            }
        }
    }
    Ok(())
}

/// Resolves all deferred `h2i_p{000..127}.spool` partitions into:
/// - `vecs.addrs.*.first_index`, `vecs.addrs.*.first_txout`, & `vecs.addrs.*.bytes`
/// - `h2i_frozen_{0..7}.bin` (`RadixH2i`) + live tail Fjall `h2i0..7`
/// - `vecs.outputs.type_index` & `vecs.inputs.type_index`
/// - patched `stores.utxos` (bottom-level clean rewrite) & `a2u0..7`
///
/// Returns `Ok(Some(final_lengths))` on completion, or `Ok(None)` if `exit` triggered early.
pub(super) fn bulk_resolve_h2i(
    stores: &mut Stores,
    vecs: &mut Vecs,
    lengths: &Lengths,
    exit: &Exit,
) -> Result<Option<Lengths>> {
    let total_start = Instant::now();
    let mut tmp = Some(TempDirGuard::create(stores.stores_dir(), "h2i_bulk_tmp")?);
    let tmp_dir = tmp.as_ref().unwrap().path().to_path_buf();
    let stores_dir = stores.stores_dir().to_path_buf();
    let total_outputs = lengths.txout_index.to_usize();
    let total_inputs = lengths.txin_index.to_usize();
    let total_heights = lengths.height.to_usize();

    // --- Pass 2A: Deduplicate all 128 partitions across 8 work-stealing workers ---
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    let t2a = Instant::now();
    let mut uniq_counts = [0usize; PARTITIONS];
    let mut part_at_counts = [[0usize; 8]; PARTITIONS];
    {
        let next_part = AtomicUsize::new(0);
        let abort = AtomicBool::new(false);
        type PartCounts = Vec<(usize, [usize; 8])>;
        let worker_results: Result<Vec<PartCounts>> = thread::scope(|s| {
            let mut handles = Vec::with_capacity(PASS2A_WORKERS);
            for _ in 0..PASS2A_WORKERS {
                let next_part = &next_part;
                let abort = &abort;
                let stores_dir = stores_dir.as_path();
                let tmp_dir = tmp_dir.as_path();
                handles.push(s.spawn(move || -> Result<Vec<(usize, [usize; 8])>> {
                    let mut set = PartKeySet::new();
                    let mut reader = SpoolReader::new();
                    let mut results = Vec::with_capacity(PARTITIONS / PASS2A_WORKERS + 2);
                    loop {
                        if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
                            return Ok(results);
                        }
                        let p = next_part.fetch_add(1, Ordering::Relaxed);
                        if p >= PARTITIONS {
                            return Ok(results);
                        }
                        let res = (|| -> Result<[usize; 8]> {
                            let spool_path = DeferredH2iSpool::spool_path(stores_dir, p);
                            let spool_len =
                                fs::metadata(&spool_path).map_or(0, |m| m.len()) as usize;
                            // Mainnet averages ~34.2 B/unique address; /32 leaves headroom to avoid grow().
                            let expected = (spool_len / 32).max(1024);
                            set.reset_for(expected);
                            #[cfg(debug_assertions)]
                            let mut debug_arena: Vec<u8> = Vec::new();
                            #[cfg(debug_assertions)]
                            let mut debug_payloads: FxHashMap<u64, (usize, u8)> =
                                FxHashMap::default();
                            reader.reset(&spool_path)?;
                            let uniq_path = tmp_dir.join(format!("uniq_p{p:03}.spool"));
                            let mut writer =
                                BufWriter::with_capacity(256 * 1024, open_nocache_rw(&uniq_path)?);
                            let mut prev_txout = 0u64;
                            let mut at_counts = [0usize; 8];
                            let mut seen = 0usize;
                            while let Some((addr_hash, txout_index, at, payload)) =
                                reader.next_record()?
                            {
                                if (seen & EXIT_CHECK_MASK) == 0
                                    && (abort.load(Ordering::Relaxed) || exit.is_shutting_down())
                                {
                                    return Ok(at_counts);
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
                                        .ok_or(Error::InvalidData(
                                            "deferred h2i spool out of txout order",
                                        ))?;
                                    prev_txout = txout_index;
                                    write_uvarint((delta << 3) | u64::from(at), &mut writer)?;
                                    at_counts[at as usize] += 1;
                                }
                                #[cfg(debug_assertions)]
                                if !is_new
                                    && KEEPS_BYTES[at as usize]
                                    && let Some(bytes) = payload
                                    && let Some(&(off, len)) = debug_payloads.get(&key)
                                    && &debug_arena[off..off + usize::from(len)] != bytes
                                {
                                    return Err(Error::Internal(
                                        "Address hash collision in deferred h2i",
                                    ));
                                }
                            }
                            reader.close();
                            writer.flush()?;
                            Ok(at_counts)
                        })();
                        match res {
                            Ok(at_counts) => results.push((p, at_counts)),
                            Err(err) => {
                                abort.store(true, Ordering::Relaxed);
                                return Err(err);
                            }
                        }
                    }
                }));
            }
            let mut all = Vec::with_capacity(PASS2A_WORKERS);
            for h in handles {
                all.push(h.join().unwrap()?);
            }
            Ok(all)
        });
        for chunk in worker_results? {
            for (p, at_counts) in chunk {
                part_at_counts[p] = at_counts;
                uniq_counts[p] = at_counts.iter().sum();
            }
        }
    }
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    let total_unique: usize = uniq_counts.iter().sum();
    info!(
        "Deferred h2i Pass 2A: deduplicated {total_unique} unique addresses across {PARTITIONS} partitions in {:.2?}",
        t2a.elapsed()
    );

    // --- Pass 2-Merge: 128-leaf Loser Tree + slice varints + async PCO first_txout ---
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

    let mut uniq_readers: Vec<VarintReader> = (0..PARTITIONS)
        .map(|p| VarintReader::open(&tmp_dir.join(format!("uniq_p{p:03}.spool"))))
        .collect::<io::Result<_>>()?;
    let mut ti_writers: Vec<FastU32Writer> = (0..PARTITIONS)
        .map(|p| FastU32Writer::create(&tmp_dir.join(format!("ti_p{p:03}.spool"))))
        .collect::<io::Result<_>>()?;

    let mut prev_txouts = [0u64; PARTITIONS];
    let mut init_keys = [EXHAUSTED_KEY; PARTITIONS];
    for (p, reader) in uniq_readers.iter_mut().enumerate() {
        if let Some(v) = reader.next_uvarint()? {
            let delta = v >> 3;
            let at = (v & 7) as u8;
            prev_txouts[p] = delta;
            init_keys[p] = pack_merge_key(delta, at, p);
        }
    }
    let mut loser_tree = LoserTree::new(init_keys);

    let mut next_ti = [0u32; 8];
    let mut frozen_addr_counts = [0u32; 8];
    let mut frozen_captured = false;
    let mut next_height = 0usize;
    let mut merged = 0usize;

    {
        let p2pk65_fi = &mut vecs.addrs.p2pk65.first_index;
        let p2pk33_fi = &mut vecs.addrs.p2pk33.first_index;
        let p2pkh_fi = &mut vecs.addrs.p2pkh.first_index;
        let p2sh_fi = &mut vecs.addrs.p2sh.first_index;
        let p2wpkh_fi = &mut vecs.addrs.p2wpkh.first_index;
        let p2wsh_fi = &mut vecs.addrs.p2wsh.first_index;
        let p2tr_fi = &mut vecs.addrs.p2tr.first_index;
        let p2a_fi = &mut vecs.addrs.p2a.first_index;

        let p2pkh_ft = &mut vecs.addrs.p2pkh.first_txout;
        let p2sh_ft = &mut vecs.addrs.p2sh.first_txout;
        let p2wpkh_ft = &mut vecs.addrs.p2wpkh.first_txout;
        let p2wsh_ft = &mut vecs.addrs.p2wsh.first_txout;

        // Bounded async PCO writer keeps <= (4 active + 4 queued + 1 writing + 2 recycled) × 4 MiB
        // = <= 44 MiB (< 64 MiB cap) while overlapping compression with the 128-way merge.
        let (ft_tx, ft_rx) = bounded::<(u8, Vec<TxOutIndex>)>(4);
        let (recycle_tx, recycle_rx) = bounded::<Vec<TxOutIndex>>(2);

        let merge_res: Result<()> = thread::scope(|s| {
            let writer_handle = s.spawn(move || -> Result<()> {
                fn flush_batch<I: VecIndex>(
                    vec: &mut PcoVec<I, TxOutIndex>,
                    batch: &[TxOutIndex],
                    exit: &Exit,
                ) -> Result<()> {
                    for &txout in batch {
                        vec.push(txout);
                    }
                    if exit.is_shutting_down() {
                        return Ok(());
                    }
                    let _lock = exit.lock();
                    vec.write()?;
                    Ok(())
                }

                while let Ok((slot, mut batch)) = ft_rx.recv() {
                    if exit.is_shutting_down() {
                        return Ok(());
                    }
                    match slot {
                        0 => flush_batch(p2pkh_ft, &batch, exit)?,
                        1 => flush_batch(p2sh_ft, &batch, exit)?,
                        2 => flush_batch(p2wpkh_ft, &batch, exit)?,
                        3 => flush_batch(p2wsh_ft, &batch, exit)?,
                        _ => unreachable!(),
                    }
                    batch.clear();
                    let _ = recycle_tx.try_send(batch);
                }
                Ok(())
            });

            let mut ft_bufs: [Vec<TxOutIndex>; 4] =
                std::array::from_fn(|_| Vec::with_capacity(FIRST_TXOUT_BATCH_ROWS));

            let mut push_first_indexes = |counts: &[u32; 8]| {
                p2pk65_fi.push(counts[0].into());
                p2pk33_fi.push(counts[1].into());
                p2pkh_fi.push(counts[2].into());
                p2sh_fi.push(counts[3].into());
                p2wpkh_fi.push(counts[4].into());
                p2wsh_fi.push(counts[5].into());
                p2tr_fi.push(counts[6].into());
                p2a_fi.push(counts[7].into());
            };

            let loop_res: Result<()> = (|| {
                while let Some((txout, at, p)) = loser_tree.peek() {
                    if (merged & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                        return Ok(());
                    }
                    merged += 1;
                    while next_height < total_heights
                        && txout >= first_txout_by_height[next_height]
                    {
                        if next_height == frozen_h {
                            frozen_addr_counts = next_ti;
                            frozen_captured = true;
                        }
                        push_first_indexes(&next_ti);
                        next_height += 1;
                    }
                    let ti = next_ti[at as usize];
                    next_ti[at as usize] = ti.checked_add(1).expect("TypeIndex fits in u32");
                    if (2..=5).contains(&at) {
                        let slot = (at - 2) as usize;
                        let buf = &mut ft_bufs[slot];
                        buf.push(TxOutIndex::from(txout));
                        if buf.len() == FIRST_TXOUT_BATCH_ROWS {
                            let next_buf = recycle_rx
                                .try_recv()
                                .unwrap_or_else(|_| Vec::with_capacity(FIRST_TXOUT_BATCH_ROWS));
                            let full = mem::replace(buf, next_buf);
                            if ft_tx.send((slot as u8, full)).is_err() {
                                return Ok(());
                            }
                        }
                    }
                    ti_writers[p].push(ti)?;

                    let next_key = if let Some(v) = uniq_readers[p].next_uvarint()? {
                        let next_txout = prev_txouts[p] + (v >> 3);
                        let next_at = (v & 7) as u8;
                        prev_txouts[p] = next_txout;
                        pack_merge_key(next_txout, next_at, p)
                    } else {
                        EXHAUSTED_KEY
                    };
                    loser_tree.replace_winner(next_key);
                }

                while next_height < total_heights {
                    if next_height == frozen_h {
                        frozen_addr_counts = next_ti;
                        frozen_captured = true;
                    }
                    push_first_indexes(&next_ti);
                    next_height += 1;
                }

                for (slot, buf) in ft_bufs.into_iter().enumerate() {
                    if !buf.is_empty() && ft_tx.send((slot as u8, buf)).is_err() {
                        break;
                    }
                }
                Ok(())
            })();

            drop(ft_tx);
            let writer_res = writer_handle.join().unwrap();
            loop_res.and(writer_res)
        });
        merge_res?;
    }
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }

    if !frozen_captured {
        frozen_addr_counts = next_ti;
    }
    if frozen_h == 0 {
        frozen_addr_counts = [0u32; 8];
    }

    for w in &mut ti_writers {
        w.flush()?;
    }
    drop(ti_writers);
    drop(uniq_readers);
    for p in 0..PARTITIONS {
        remove_if_exists(&tmp_dir.join(format!("uniq_p{p:03}.spool")))?;
    }
    debug_assert_eq!(merged, total_unique);

    let final_lengths = lengths_with_addrs(lengths, &next_ti);
    info!(
        "Deferred h2i Pass 2-Merge: assigned {merged} canonical TypeIndexes in {:.2?}",
        t2m.elapsed()
    );

    // --- Pass 2B: lockstep parallel waves overlapped with in-order RadixH2i writer ---
    if park_if_shutdown(exit, &mut tmp) {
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
                &stores_dir,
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
    let mut addr_bytes_files: Vec<Vec<Mutex<File>>> = Vec::with_capacity(8);
    for at in 0..8 {
        if !KEEPS_BYTES[at] {
            addr_bytes_files.push(Vec::new());
            continue;
        }
        let n_addrs = next_ti[at] as usize;
        let n_chunks = n_addrs.div_ceil(addr_chunk_addrs[at]);
        let mut fs_vec = Vec::with_capacity(n_chunks);
        for c in 0..n_chunks {
            let p = tmp_dir.join(format!("addr_bytes_{at}_{c:02}.spool"));
            fs_vec.push(Mutex::new(open_nocache_rw(&p)?));
        }
        addr_bytes_files.push(fs_vec);
    }

    let num_out_chunks = total_outputs.div_ceil(1usize << TXOUT_CHUNK_SHIFT);
    let out_ti_files: Vec<Mutex<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp_dir.join(format!("out_ti_{c:02}.spool"))).map(Mutex::new)
        })
        .collect::<io::Result<_>>()?;

    let mut all_live_h2i: [Vec<(u64, u32)>; 8] = Default::default();
    let out_mask = (1u64 << TXOUT_CHUNK_SHIFT) - 1;
    let max_uniq = uniq_counts.iter().copied().max().unwrap_or(0);

    {
        let ctx = Pass2bCtx {
            stores_dir: &stores_dir,
            tmp_dir: &tmp_dir,
            uniq_counts: &uniq_counts,
            part_at_counts: &part_at_counts,
            frozen_addr_counts: &frozen_addr_counts,
            addr_chunk_addrs: &addr_chunk_addrs,
            out_mask,
            out_ti_files: &out_ti_files,
            addr_bytes_files: &addr_bytes_files,
            exit,
        };
        let mut workers: Vec<Pass2bWorker> = (0..PASS2B_WORKERS)
            .map(|_| Pass2bWorker::new(max_uniq, num_out_chunks, &addr_bytes_files))
            .collect();
        let mut prev: Vec<Part2bResult> = Vec::new();

        for start in (0..PARTITIONS).step_by(PASS2B_WORKERS) {
            if exit.is_shutting_down() {
                break;
            }
            let end = (start + PASS2B_WORKERS).min(PARTITIONS);
            let (written, results) = rayon::join(
                || {
                    write_pass2b_results(
                        &mut radix_writers,
                        &mut all_live_h2i,
                        mem::take(&mut prev),
                        exit,
                    )
                },
                || {
                    workers[..end - start]
                        .par_iter_mut()
                        .enumerate()
                        .map(|(i, w)| w.process(start + i, &ctx))
                        .collect::<Result<Vec<_>>>()
                },
            );
            written?;
            let batch = results?;
            if exit.is_shutting_down() {
                break;
            }
            prev = batch.into_iter().flatten().collect();
            debug_assert_eq!(prev.len(), end - start);
        }
        if !exit.is_shutting_down() {
            write_pass2b_results(&mut radix_writers, &mut all_live_h2i, prev, exit)?;
        }
    }

    drop(addr_bytes_files);
    drop(out_ti_files);

    if exit.is_shutting_down() {
        drop(radix_writers);
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    }

    // Finish static RadixH2i files under exit lock, then bulk-ingest live tail h2i0..7 in parallel.
    {
        let _lock = exit.lock();
        for (at, rw_opt) in radix_writers.into_iter().enumerate() {
            let id = AddrTypeId::ALL[at];
            if let Some(rw) = rw_opt {
                let table = rw.finish()?;
                stores.set_frozen_h2i(id, Some(Arc::new(table)));
            } else {
                stores.set_frozen_h2i(id, None);
                remove_if_exists(&RadixH2i::path_in(&stores_dir, id))?;
            }
        }
    }
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    let live_by_type = ByAddrType::from_fn(|id| mem::take(&mut all_live_h2i[id as usize]));
    if !stores.bulk_ingest_live_h2i(live_by_type, exit)? {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    }

    info!(
        "Deferred h2i Pass 2B: wrote RadixH2i + live h2i + chunk spools in {:.2?}",
        t2b.elapsed()
    );

    // --- Pass 2C-1: Assemble vecs.addrs.<type>.bytes ---
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    let t2c1 = Instant::now();
    if !assemble_all_addr_bytes(vecs, &next_ti, &addr_chunk_addrs, &tmp_dir, exit)?
        || park_if_shutdown(exit, &mut tmp)
    {
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-1: assembled all addrs.*.bytes in {:.2?}",
        t2c1.elapsed()
    );

    // --- Pass 2C-2: Parallel bucket inputs.txout_index & live utxos into delta-varint spools ---
    let t2c2 = Instant::now();
    let Some(live_addr_utxos) =
        bucket_inputs_and_utxos(stores, vecs, total_inputs, num_out_chunks, &tmp_dir, exit)?
    else {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    };
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-2: bucketed {total_inputs} inputs & {live_addr_utxos} addr UTXOs in {:.2?}",
        t2c2.elapsed()
    );

    // --- Pass 2C-3: Parallel chunked outputs.type_index assembly + resolve inputs & live UTXOs ---
    let t2c3 = Instant::now();
    let num_in_chunks = total_inputs.div_ceil(1usize << TXIN_CHUNK_SHIFT);
    let Some(utxo_ti) = assemble_outputs_and_resolve(
        vecs,
        lengths,
        num_in_chunks,
        live_addr_utxos,
        &tmp_dir,
        exit,
    )?
    else {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    };
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-3: wrote outputs.type_index + resolved inputs/UTXOs in {:.2?}",
        t2c3.elapsed()
    );

    // --- Pass 2C-4: Pipelined scatter + Classic+NoOp PCO inputs.type_index ---
    let t2c4 = Instant::now();
    if !assemble_inputs_type_index(vecs, total_inputs, num_in_chunks, &tmp_dir, exit)? {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    }
    if park_if_shutdown(exit, &mut tmp) {
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-4: wrote inputs.type_index ({total_inputs} rows) in {:.2?}",
        t2c4.elapsed()
    );

    // --- Pass 2C-5: Patch live utxos in-place and bulk-build a2u0..7 in one scan ---
    let t2c5 = Instant::now();
    let Some(big_txs) = collect_big_txs(vecs, lengths, exit) else {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    };
    let mut a2u = A2uSpooler::new(&tmp_dir, &final_lengths)?;
    {
        let mut ing = stores.utxos().entries.start_bulk_ingestion()?;
        let mut seq = 0usize;
        for (seen, item) in stores.utxos().entries.range::<UtxoKey>(..).enumerate() {
            if (seen & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                drop(ing);
                drop(a2u);
                let _ = park_if_shutdown(exit, &mut tmp);
                return Ok(None);
            }
            let (key, mut utxo) = item?;
            let output_type = utxo.output_type();
            if output_type.is_addr() {
                let resolved_ti = utxo_ti[seq].load(Ordering::Relaxed);
                utxo.set_type_index(TypeIndex::from(resolved_ti));
                seq += 1;
                let tx_index = utxo.tx_index();
                let vout = if let Some(&first) = big_txs.get(&tx_index) {
                    (utxo.txout_index().to_usize() - first.to_usize()) as u32
                } else {
                    key.low_vout()
                };
                a2u.push(output_type, resolved_ti, u32::from(tx_index), vout)?;
            }
            ing.write(key, utxo)?;
        }
        debug_assert_eq!(seq, utxo_ti.len());
        if exit.is_shutting_down() {
            drop(ing);
            drop(a2u);
            let _ = park_if_shutdown(exit, &mut tmp);
            return Ok(None);
        }
        let _lock = exit.lock();
        ing.finish()?;
    }
    drop(utxo_ti);
    drop(big_txs);
    debug_assert_eq!(a2u.live_count(), live_addr_utxos as usize);
    if !a2u.finish(stores, exit)? {
        let _ = park_if_shutdown(exit, &mut tmp);
        return Ok(None);
    }
    info!(
        "Deferred h2i Pass 2C-5: patched live utxos + bulk-built a2u0..7 ({live_addr_utxos} addr UTXOs) in {:.2?}; total Pass 2 = {:.2?}",
        t2c5.elapsed(),
        total_start.elapsed()
    );

    Ok(Some(final_lengths))
}

fn bucket_inputs_and_utxos(
    stores: &Stores,
    vecs: &Vecs,
    total_inputs: usize,
    num_out_chunks: usize,
    tmp_dir: &Path,
    exit: &Exit,
) -> Result<Option<u32>> {
    if num_out_chunks == 0 {
        return Ok(Some(0));
    }
    debug_assert_eq!(vecs.inputs.txout_index.stored_len(), total_inputs);

    let in_by_out_files: Vec<Mutex<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp_dir.join(format!("in_by_out_{c:02}.spool"))).map(Mutex::new)
        })
        .collect::<io::Result<_>>()?;
    let utxo_by_out_files: Vec<Mutex<File>> = (0..num_out_chunks)
        .map(|c| {
            open_nocache_rw(&tmp_dir.join(format!("utxo_by_out_{c:02}.spool"))).map(Mutex::new)
        })
        .collect::<io::Result<_>>()?;

    let out_mask = (1u64 << TXOUT_CHUNK_SHIFT) - 1;
    let num_in_workers = if total_inputs == 0 {
        0
    } else {
        PASS2C2_WORKERS.min(total_inputs.div_ceil(1 << 16))
    };
    let txout_index = &*vecs.inputs.txout_index;
    let abort = AtomicBool::new(false);

    let live_addr_utxos = thread::scope(|s| -> Result<u32> {
        let mut handles = Vec::with_capacity(num_in_workers);
        let stride = if num_in_workers > 0 {
            total_inputs.div_ceil(num_in_workers)
        } else {
            0
        };
        for w in 0..num_in_workers {
            let start = (w * stride).min(total_inputs);
            let end = ((w + 1) * stride).min(total_inputs);
            if start >= end {
                continue;
            }
            let abort = &abort;
            let in_by_out_files = &in_by_out_files;
            handles.push(s.spawn(move || -> Result<()> {
                let mut cursor = txout_index.range_cursor_at(start, end);
                let mut bufs: Vec<DeltaBlockBuf> =
                    (0..num_out_chunks).map(|_| DeltaBlockBuf::new()).collect();
                let mut txin_idx = start as u64;
                let mut remaining = end - start;
                let mut io_err: Option<io::Error> = None;

                while remaining > 0 {
                    if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
                        return Ok(());
                    }
                    let step = remaining.min(1 << 16);
                    cursor.for_each(step, |txout| {
                        if io_err.is_none() && !txout.is_coinbase() {
                            let txout_u = u64::from(txout);
                            let chunk = (txout_u >> TXOUT_CHUNK_SHIFT) as usize;
                            let off = (txout_u & out_mask) as u32;
                            if let Err(err) =
                                bufs[chunk].push(txin_idx, off, &in_by_out_files[chunk])
                            {
                                io_err = Some(err);
                            }
                        }
                        txin_idx += 1;
                    });
                    if let Some(err) = io_err {
                        abort.store(true, Ordering::Relaxed);
                        return Err(err.into());
                    }
                    remaining -= step;
                }
                debug_assert_eq!(txin_idx, end as u64);

                for (c, buf) in bufs.iter_mut().enumerate() {
                    if let Err(err) = buf.flush(&in_by_out_files[c]) {
                        abort.store(true, Ordering::Relaxed);
                        return Err(err.into());
                    }
                }
                Ok(())
            }));
        }

        // Overlap Fjall live UTXO scan on the main thread with the parallel inputs.txout_index scan.
        let utxo_res: Result<u32> = (|| {
            let mut utxo_bufs: Vec<DeltaBlockBuf> =
                (0..num_out_chunks).map(|_| DeltaBlockBuf::new()).collect();
            let mut live_addr_utxos = 0u32;
            for (seen, item) in stores.utxos().entries.range::<UtxoKey>(..).enumerate() {
                if (seen & EXIT_CHECK_MASK) == 0
                    && (abort.load(Ordering::Relaxed) || exit.is_shutting_down())
                {
                    return Ok(live_addr_utxos);
                }
                let (_, utxo) = item?;
                if utxo.output_type().is_addr() {
                    let txout_u = u64::from(utxo.txout_index());
                    let chunk = (txout_u >> TXOUT_CHUNK_SHIFT) as usize;
                    let off = (txout_u & out_mask) as u32;
                    utxo_bufs[chunk].push(
                        u64::from(live_addr_utxos),
                        off,
                        &utxo_by_out_files[chunk],
                    )?;
                    live_addr_utxos = live_addr_utxos
                        .checked_add(1)
                        .expect("live_addr_utxos fits in u32");
                }
            }
            for (c, buf) in utxo_bufs.iter_mut().enumerate() {
                buf.flush(&utxo_by_out_files[c])?;
            }
            Ok(live_addr_utxos)
        })();

        if utxo_res.is_err() {
            abort.store(true, Ordering::Relaxed);
        }
        let mut first_err = None;
        for h in handles {
            if let Err(err) = h.join().unwrap()
                && first_err.is_none()
            {
                first_err = Some(err);
            }
        }
        let count = utxo_res?;
        if let Some(err) = first_err {
            return Err(err);
        }
        Ok(count)
    })?;

    drop(in_by_out_files);
    drop(utxo_by_out_files);
    if exit.is_shutting_down() {
        return Ok(None);
    }
    Ok(Some(live_addr_utxos))
}

/// Computes prefix base counters `[op_return, p2ms, empty, unknown]` at the start of every output
/// chunk (plus grand totals at index `num_out_chunks`) so Pass 2C-3 chunks can assemble in parallel.
fn count_non_addr_outputs(
    output_type: &BytesVec<TxOutIndex, OutputType>,
    total_outputs: usize,
    num_out_chunks: usize,
    exit: &Exit,
) -> Option<Vec<[u32; 4]>> {
    if num_out_chunks == 0 {
        return Some(vec![[0u32; 4]]);
    }
    debug_assert_eq!(output_type.stored_len(), total_outputs);

    let chunk_counts: Vec<[u32; 4]> = (0..num_out_chunks)
        .into_par_iter()
        .map(|c| {
            let chunk_start = c << TXOUT_CHUNK_SHIFT;
            let chunk_end = ((c + 1) << TXOUT_CHUNK_SHIFT).min(total_outputs);
            let mut cursor = output_type.range_cursor_at(chunk_start, chunk_end);
            let mut remaining = chunk_end - chunk_start;
            let mut counts = [0u32; 4];
            while remaining > 0 {
                if exit.is_shutting_down() {
                    return counts;
                }
                let step = remaining.min(1 << 18);
                cursor.for_each(step, |ot| match ot {
                    OutputType::OpReturn => counts[0] += 1,
                    OutputType::P2MS => counts[1] += 1,
                    OutputType::EmptyScript => counts[2] += 1,
                    OutputType::UnknownScript => counts[3] += 1,
                    _ => {}
                });
                remaining -= step;
            }
            counts
        })
        .collect();

    if exit.is_shutting_down() {
        return None;
    }

    let mut bases = Vec::with_capacity(num_out_chunks + 1);
    let mut running = [0u32; 4];
    bases.push(running);
    for counts in chunk_counts {
        for j in 0..4 {
            running[j] += counts[j];
        }
        bases.push(running);
    }
    Some(bases)
}

/// Runs `max_workers` parallel chunk producers over a recycled `(n_workers + 1)` buffer pool while
/// the caller consumes completed chunks in strict `0..num_chunks` order.
#[allow(
    clippy::too_many_arguments,
    reason = "4 pipeline control args and 4 distinct stage callbacks (init, fill, finish, write)"
)]
fn run_ordered_chunk_pipeline<W>(
    num_chunks: usize,
    max_chunk_len: usize,
    max_workers: usize,
    exit: &Exit,
    init_worker: impl Fn() -> W + Sync,
    fill_chunk: impl Fn(&mut W, usize, &mut Vec<TypeIndex>, &AtomicBool) -> Result<bool> + Sync,
    finish_worker: impl Fn(W) -> Result<()> + Sync,
    mut write_chunk: impl FnMut(&[TypeIndex]) -> Result<()>,
) -> Result<bool> {
    if num_chunks == 0 {
        return Ok(!exit.is_shutting_down());
    }

    struct DoneGuard<'a> {
        abort: &'a AtomicBool,
        done_tx: &'a Sender<Option<(usize, Vec<TypeIndex>)>>,
        armed: bool,
    }

    impl Drop for DoneGuard<'_> {
        fn drop(&mut self) {
            if self.armed {
                self.abort.store(true, Ordering::Release);
                let _ = self.done_tx.try_send(None);
            }
        }
    }

    let n_workers = max_workers.min(num_chunks);
    let pool_size = (n_workers + 1).min(num_chunks);
    let next_chunk = AtomicUsize::new(0);
    let abort = AtomicBool::new(false);
    let (free_buf_tx, free_buf_rx) = bounded::<Vec<TypeIndex>>(pool_size);
    for _ in 0..pool_size {
        let _ = free_buf_tx.send(Vec::with_capacity(max_chunk_len));
    }
    let (done_tx, done_rx) = bounded::<Option<(usize, Vec<TypeIndex>)>>(pool_size);

    let pass_res: Result<()> = thread::scope(|s| {
        let mut handles = Vec::with_capacity(n_workers);
        for _ in 0..n_workers {
            let next_chunk = &next_chunk;
            let abort = &abort;
            let free_buf_rx = free_buf_rx.clone();
            let done_tx = done_tx.clone();
            let init_worker = &init_worker;
            let fill_chunk = &fill_chunk;
            let finish_worker = &finish_worker;
            handles.push(s.spawn(move || -> Result<()> {
                let mut state = init_worker();

                loop {
                    if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
                        return Ok(());
                    }
                    let Ok(mut buf) = free_buf_rx.recv() else {
                        break;
                    };
                    if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
                        abort.store(true, Ordering::Release);
                        let _ = done_tx.try_send(None);
                        return Ok(());
                    }
                    let c = next_chunk.fetch_add(1, Ordering::Relaxed);
                    if c >= num_chunks {
                        break;
                    }
                    let mut guard = DoneGuard {
                        abort,
                        done_tx: &done_tx,
                        armed: true,
                    };

                    match fill_chunk(&mut state, c, &mut buf, abort) {
                        Ok(true) => {
                            guard.armed = false;
                            if done_tx.send(Some((c, buf))).is_err() {
                                break;
                            }
                        }
                        Ok(false) => {
                            guard.armed = false;
                            abort.store(true, Ordering::Release);
                            let _ = done_tx.try_send(None);
                            return Ok(());
                        }
                        Err(err) => {
                            guard.armed = false;
                            abort.store(true, Ordering::Release);
                            let _ = done_tx.try_send(None);
                            return Err(err);
                        }
                    }
                }

                if !abort.load(Ordering::Acquire)
                    && !exit.is_shutting_down()
                    && let Err(err) = finish_worker(state)
                {
                    abort.store(true, Ordering::Release);
                    return Err(err);
                }
                Ok(())
            }));
        }

        drop(done_tx);
        drop(free_buf_rx);

        let mut pending: BTreeMap<usize, Vec<TypeIndex>> = BTreeMap::new();
        let mut next_write = 0usize;
        let mut first_err: Option<Error> = None;

        while next_write < num_chunks {
            if abort.load(Ordering::Acquire) || exit.is_shutting_down() {
                abort.store(true, Ordering::Release);
                break;
            }
            let Some((c, buf)) = done_rx.recv().ok().flatten() else {
                abort.store(true, Ordering::Release);
                break;
            };
            pending.insert(c, buf);
            while let Some(buf) = pending.remove(&next_write) {
                if abort.load(Ordering::Acquire) || exit.is_shutting_down() {
                    abort.store(true, Ordering::Release);
                    break;
                }
                if let Err(err) = write_chunk(&buf) {
                    abort.store(true, Ordering::Release);
                    first_err = Some(err);
                    break;
                }
                if abort.load(Ordering::Acquire) || exit.is_shutting_down() {
                    abort.store(true, Ordering::Release);
                    break;
                }
                next_write += 1;
                let _ = free_buf_tx.send(buf);
            }
            if first_err.is_some() || abort.load(Ordering::Acquire) {
                break;
            }
        }

        drop(free_buf_tx);
        drop(pending);
        drop(done_rx);

        for h in handles {
            if let Err(err) = h.join().unwrap()
                && first_err.is_none()
            {
                first_err = Some(err);
            }
        }
        match first_err {
            Some(err) => Err(err),
            None => Ok(()),
        }
    });

    pass_res?;
    Ok(!exit.is_shutting_down())
}

fn assemble_outputs_and_resolve(
    vecs: &mut Vecs,
    lengths: &Lengths,
    num_in_chunks: usize,
    live_addr_utxos: u32,
    tmp_dir: &Path,
    exit: &Exit,
) -> Result<Option<Vec<AtomicU32>>> {
    let total_outputs = lengths.txout_index.to_usize();
    let num_out_chunks = total_outputs.div_ceil(1usize << TXOUT_CHUNK_SHIFT);
    let Some(non_addr_bases) =
        count_non_addr_outputs(&vecs.outputs.output_type, total_outputs, num_out_chunks, exit)
    else {
        return Ok(None);
    };
    let totals = non_addr_bases[num_out_chunks];
    debug_assert_eq!(totals[0] as usize, lengths.op_return_output_index.to_usize());
    debug_assert_eq!(totals[1] as usize, lengths.p2ms_output_index.to_usize());
    debug_assert_eq!(totals[2] as usize, lengths.empty_script_output_index.to_usize());
    debug_assert_eq!(
        totals[3] as usize,
        lengths.unknown_script_output_index.to_usize()
    );

    {
        let _lock = exit.lock();
        vecs.outputs.type_index.truncate_if_needed_at(0)?;
        if total_outputs > 0 {
            // Mainnet outputs.type_index compresses to ~1.7-2.2 B/output; reserving
            // 2.5 B/output (sparse on APFS) eliminates mid-pass region copies.
            let est_bytes = total_outputs
                .saturating_mul(5)
                .div_ceil(2)
                .saturating_add(64);
            vecs.outputs.type_index.region().reserve_capacity(est_bytes)?;
        }
    }

    let in_by_in_files: Vec<Mutex<File>> = (0..num_in_chunks)
        .map(|k| open_nocache_rw(&tmp_dir.join(format!("in_by_in_{k:02}.spool"))).map(Mutex::new))
        .collect::<io::Result<_>>()?;
    let utxo_ti: Vec<AtomicU32> = (0..live_addr_utxos as usize)
        .map(|_| AtomicU32::new(0))
        .collect();

    let output_type = &vecs.outputs.output_type;
    let outputs_type_index = &mut vecs.outputs.type_index;
    let in_mask = (1u64 << TXIN_CHUNK_SHIFT) - 1;
    let max_chunk_len = total_outputs.min(1usize << TXOUT_CHUNK_SHIFT);

    let completed = run_ordered_chunk_pipeline(
        num_out_chunks,
        max_chunk_len,
        PASS2C3_WORKERS,
        exit,
        || {
            (
                vec![0u8; DELTA_BLOCK_BYTES + SPOOL_READ_CHUNK],
                (0..num_in_chunks)
                    .map(|_| DeltaBlockBuf::new())
                    .collect::<Vec<_>>(),
            )
        },
        |(spool_read_buf, in_by_in_bufs), c, slice, abort| {
            let chunk_start = c << TXOUT_CHUNK_SHIFT;
            let chunk_end = ((c + 1) << TXOUT_CHUNK_SHIFT).min(total_outputs);
            let chunk_len = chunk_end - chunk_start;
            slice.clear();
            slice.resize(chunk_len, TypeIndex::from(0u32));

            // Fill non-address outputs from `outputs.output_type` using prefix bases.
            let [mut op_return_n, mut p2ms_n, mut empty_n, mut unknown_n] = non_addr_bases[c];
            let mut cursor = output_type.range_cursor_at(chunk_start, chunk_end);
            let mut i = 0usize;
            let mut remaining = chunk_len;
            while remaining > 0 {
                if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
                    return Ok(false);
                }
                let step = remaining.min(1 << 18);
                cursor.for_each(step, |ot| {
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
                remaining -= step;
            }

            // Scatter address outputs from `out_ti_{c:02}.spool` and unlink temp spool immediately.
            let out_path = tmp_dir.join(format!("out_ti_{c:02}.spool"));
            if !stream_delta_blocks(&out_path, spool_read_buf, abort, exit, |off, ti| {
                slice[off as usize] = TypeIndex::from(ti);
                Ok(())
            })? {
                return Ok(false);
            }
            let _ = fs::remove_file(&out_path);

            // Resolve inputs whose spent output lives in chunk `c`, then unlink temp spool.
            let in_path = tmp_dir.join(format!("in_by_out_{c:02}.spool"));
            if !stream_delta_blocks(&in_path, spool_read_buf, abort, exit, |txin_u, out_off| {
                let ti = u32::from(slice[out_off as usize]);
                let in_chunk = (txin_u >> TXIN_CHUNK_SHIFT) as usize;
                let in_off = txin_u & in_mask;
                in_by_in_bufs[in_chunk].push(in_off, ti, &in_by_in_files[in_chunk])
            })? {
                return Ok(false);
            }
            let _ = fs::remove_file(&in_path);

            // Resolve live address UTXOs whose output lives in chunk `c`, then unlink temp spool.
            let utxo_path = tmp_dir.join(format!("utxo_by_out_{c:02}.spool"));
            if !stream_delta_blocks(&utxo_path, spool_read_buf, abort, exit, |seq, out_off| {
                utxo_ti[seq as usize]
                    .store(u32::from(slice[out_off as usize]), Ordering::Relaxed);
                Ok(())
            })? {
                return Ok(false);
            }
            let _ = fs::remove_file(&utxo_path);

            Ok(true)
        },
        |(_, mut in_by_in_bufs)| {
            for (k, ib) in in_by_in_bufs.iter_mut().enumerate() {
                ib.flush(&in_by_in_files[k])?;
            }
            Ok(())
        },
        |slice| {
            for sub in slice.chunks(PCO_WRITE_BATCH) {
                if exit.is_shutting_down() {
                    break;
                }
                let _lock = exit.lock();
                outputs_type_index.write_slice(sub)?;
            }
            Ok(())
        },
    )?;

    drop(in_by_in_files);
    if !completed {
        return Ok(None);
    }
    Ok(Some(utxo_ti))
}

fn assemble_inputs_type_index(
    vecs: &mut Vecs,
    total_inputs: usize,
    num_in_chunks: usize,
    tmp_dir: &Path,
    exit: &Exit,
) -> Result<bool> {
    {
        let _lock = exit.lock();
        vecs.inputs.type_index.truncate_if_needed_at(0)?;
        if total_inputs > 0 {
            // Mainnet inputs.type_index compresses to ~2.02 B/input (~7.28 GB); reserving
            // 2.5 B/input (~9.0 GB virtual, sparse on APFS) eliminates mid-pass region copies.
            let est_bytes = total_inputs
                .saturating_mul(5)
                .div_ceil(2)
                .saturating_add(64);
            vecs.inputs.type_index.region().reserve_capacity(est_bytes)?;
        }
    }

    let max_chunk_len = total_inputs.min(1usize << TXIN_CHUNK_SHIFT);
    run_ordered_chunk_pipeline(
        num_in_chunks,
        max_chunk_len,
        PASS2C4_WORKERS,
        exit,
        || vec![0u8; DELTA_BLOCK_BYTES + SPOOL_READ_CHUNK],
        |spool_read_buf, k, buf, abort| {
            let chunk_start = k << TXIN_CHUNK_SHIFT;
            let chunk_end = ((k + 1) << TXIN_CHUNK_SHIFT).min(total_inputs);
            let chunk_len = chunk_end - chunk_start;
            buf.clear();
            buf.resize(chunk_len, TypeIndex::COINBASE);

            let path = tmp_dir.join(format!("in_by_in_{k:02}.spool"));
            if !stream_delta_blocks(&path, spool_read_buf, abort, exit, |off, ti| {
                buf[off as usize] = TypeIndex::from(ti);
                Ok(())
            })? {
                return Ok(false);
            }
            let _ = fs::remove_file(&path);
            Ok(true)
        },
        |_| Ok(()),
        |buf| {
            for sub in buf.chunks(PCO_WRITE_BATCH) {
                if exit.is_shutting_down() {
                    break;
                }
                let _lock = exit.lock();
                vecs.inputs.type_index.write_slice_classic_noop(sub)?;
            }
            Ok(())
        },
    )
}

fn stream_delta_blocks(
    path: &Path,
    buf: &mut [u8],
    abort: &AtomicBool,
    exit: &Exit,
    mut on_rec: impl FnMut(u64, u32) -> io::Result<()>,
) -> io::Result<bool> {
    debug_assert!(buf.len() >= DELTA_BLOCK_BYTES + SPOOL_READ_CHUNK);
    let mut file = File::open(path)?;
    set_nocache(&file);
    let mut pos = 0usize;
    let mut filled = 0usize;
    let mut eof = false;

    loop {
        if abort.load(Ordering::Relaxed) || exit.is_shutting_down() {
            return Ok(false);
        }
        if filled - pos < DELTA_HDR_BYTES && !eof {
            refill_aligned(
                &mut file,
                buf,
                &mut pos,
                &mut filled,
                SPOOL_READ_CHUNK,
                &mut eof,
            )?;
        }
        let avail = filled - pos;
        if avail == 0 {
            return Ok(true);
        }
        if avail < DELTA_HDR_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated delta spool block header",
            ));
        }

        let block_bytes = u32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap()) as usize;
        let payload_len = u32::from_le_bytes(buf[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let count = u32::from_le_bytes(buf[pos + 8..pos + 12].try_into().unwrap());
        if !(DELTA_HDR_BYTES..=DELTA_BLOCK_BYTES).contains(&block_bytes)
            || DELTA_HDR_BYTES + payload_len > block_bytes
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid delta spool block header",
            ));
        }
        if filled - pos < block_bytes {
            if !eof {
                refill_aligned(
                    &mut file,
                    buf,
                    &mut pos,
                    &mut filled,
                    SPOOL_READ_CHUNK,
                    &mut eof,
                )?;
            }
            if filled - pos < block_bytes {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated delta spool block body",
                ));
            }
        }

        let data = &buf[pos + DELTA_HDR_BYTES..pos + DELTA_HDR_BYTES + payload_len];
        let mut rpos = 0usize;
        let mut key = 0u64;
        for _ in 0..count {
            if rpos >= data.len() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated delta spool key",
                ));
            }
            let b0 = data[rpos];
            let delta = if b0 < 0x80 {
                rpos += 1;
                u64::from(b0)
            } else if rpos + 1 < data.len() && data[rpos + 1] < 0x80 {
                let b1 = data[rpos + 1];
                rpos += 2;
                u64::from(b0 & 0x7f) | (u64::from(b1) << 7)
            } else {
                decode_uvarint64_slow(data, &mut rpos)?
            };
            if rpos + 4 > data.len() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated delta spool value",
                ));
            }
            key = key.checked_add(delta).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "delta spool key overflow")
            })?;
            let val = u32::from_le_bytes(data[rpos..rpos + 4].try_into().unwrap());
            rpos += 4;
            on_rec(key, val)?;
        }
        if rpos != payload_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "delta spool block payload length mismatch",
            ));
        }
        pos += block_bytes;
    }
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
    if !assemble_one_addr_bytes(
        &mut vecs.addrs.p2pk65.bytes,
        0,
        next_ti[0] as usize,
        chunk_addrs[0],
        tmp_dir,
        exit,
    )? {
        return Ok(false);
    }
    if !assemble_one_addr_bytes(
        &mut vecs.addrs.p2pk33.bytes,
        1,
        next_ti[1] as usize,
        chunk_addrs[1],
        tmp_dir,
        exit,
    )? {
        return Ok(false);
    }
    if !assemble_one_addr_bytes(
        &mut vecs.addrs.p2tr.bytes,
        6,
        next_ti[6] as usize,
        chunk_addrs[6],
        tmp_dir,
        exit,
    )? {
        return Ok(false);
    }
    assemble_one_addr_bytes(
        &mut vecs.addrs.p2a.bytes,
        7,
        next_ti[7] as usize,
        chunk_addrs[7],
        tmp_dir,
        exit,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_recent_addr_set_has_zero_false_positives() {
        let mut set = ExactRecentAddrSet::for_backlog(100);
        // First time must always report false (not seen).
        for i in 0u64..200_000 {
            let h = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (i >> 7);
            let at = (i & 7) as u8;
            assert!(!set.seen_or_insert(at, h));
            // Immediate second sight must report true.
            assert!(set.seen_or_insert(at, h));
            // Different addr_type at same hash must report false!
            let other_at = (at + 1) & 7;
            assert!(!set.seen_or_insert(other_at, h));
        }
    }

    #[test]
    fn pack_unpack_occ_meta_roundtrip() {
        for (txout, at, has_bytes) in [
            (0u64, 0u8, false),
            (123_456_789, 7, true),
            ((1u64 << 36) - 1, 5, true),
            (4_000_000_000, 2, false),
        ] {
            let packed = pack_occ_meta(txout, at, has_bytes);
            assert_eq!(unpack_occ_meta(packed), (txout, at, has_bytes));
        }
    }
}
