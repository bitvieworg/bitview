use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::Instant,
};

use bitview_primitives::{AddrTypeId, BlockHashPrefix, ByAddrType, TxOutIndex, TypeIndex};
use bitview_error::{Error, OptionData, Result};
use bitview_exit::Exit;
use bitview_store::set_nocache;
use bitview_primitives::{Height, OutPoint, OutputType, StoreValue, TxIndex, TxidPrefix, Unit, Vout};
use crossbeam_channel::bounded;
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{ReadableVec, VecIndex};

use super::{
    AddrIndexOutPoint, AddrIndexTxIndex, Stores, UtxoKey,
    dense_a2t::{DenseA2t, DenseA2tWriter, EncodedStripe, Scatter, encode_stripe_from_scatter},
    radix_txid::{self, RadixTxid, RadixTxidWriter},
};
use crate::{Lengths, Vecs, constants::overwritten_tx_index};

/// Below this transaction count, build `txid_prefix_to_tx_index` directly in RAM without spooling.
const TXID_IN_RAM_MAX: usize = 2_000_000;
/// Radix bucket count for `txid_prefix_to_tx_index` (top 8 bits of BE key -> ~67 MiB/bucket on
/// mainnet, keeping 3-stage Phase 2 in-flight memory well under 512 MiB).
const TXID_BUCKETS: usize = 256;
/// 4 KiB-aligned Phase-1 writer buffer divisible by 12 B (`48 x 4 KiB = 16,384 x 12 B = 192 KiB`).
const TXID_WRITER_BUF_BYTES: usize = 192 * 1024;
/// Transactions per Rayon chunk in `collect_big_txs`.
const BIG_TX_CHUNK_TXS: usize = 1 << 23;
/// Entries buffered per `(addr_type, stripe)` in `A2uSpooler` before flushing one 96 KiB chunk.
const A2U_CHUNK_ENTRIES: usize = 8_192;
/// Address stripe width: 2^23 = 8,388,608 addresses per stripe (~145 MB compact spool avg for `a2t`,
/// ~10-40 MB/stripe for `a2u` on mainnet).
const ADDR_STRIPE_SHIFT: u32 = 23;
const ADDR_STRIPE_WIDTH: usize = 1 << ADDR_STRIPE_SHIFT;
const ADDR_STRIPE_MASK: u32 = (ADDR_STRIPE_WIDTH as u32) - 1;
/// Bit 23 of the 3-byte local address flags a zero `tx_delta` (omits the varint byte).
const _: () = assert!(ADDR_STRIPE_SHIFT == 23);
/// Per-worker encoded block flush threshold (~15k postings per self-contained block).
const WORKER_BLOCK_FLUSH_BYTES: usize = 64 * 1024;
/// Per-stripe staging flush threshold; writes align to 16 KiB (APFS 4 KiB & M-series page size).
const SPOOL_WRITE_FLUSH_BYTES: usize = 256 * 1024;
const SPOOL_ALIGN_BYTES: usize = 16 * 1024;
const SPOOL_READ_BUF_BYTES: usize = 4 * 1024 * 1024;
const SPOOL_BLOCK_HEADER_BYTES: usize = 12;
/// Check `exit.is_shutting_down()` every N records during long scans.
const EXIT_CHECK_MASK: usize = (1 << 18) - 1;

pub(super) struct TempDirGuard(PathBuf);

impl TempDirGuard {
    pub(super) fn create(parent: &Path, name: &str) -> Result<Self> {
        let dir = parent.join(name);
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn open_nocache_rw(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    set_nocache(&file);
    Ok(file)
}

fn open_nocache_read(path: &Path) -> io::Result<File> {
    let file = File::open(path)?;
    set_nocache(&file);
    Ok(file)
}

pub(super) fn stream_fixed_records(
    path: &Path,
    rec_size: usize,
    buf: &mut [u8],
    mut on_rec: impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = open_nocache_read(path)?;
    let mut remaining = file.metadata()?.len() as usize;
    debug_assert_eq!(remaining % rec_size, 0);
    let step = (buf.len() / rec_size) * rec_size;
    debug_assert!(step > 0);
    while remaining > 0 {
        let to_read = remaining.min(step);
        file.read_exact(&mut buf[..to_read])?;
        for rec in buf[..to_read].chunks_exact(rec_size) {
            on_rec(rec)?;
        }
        remaining -= to_read;
    }
    Ok(())
}

pub(super) fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

pub(super) fn frozen_height(height: usize) -> usize {
    height.saturating_sub(crate::constants::RECHECKED_BLOCKS)
}

fn frozen_tx_boundary(vecs: &Vecs, lengths: &Lengths) -> Result<u32> {
    let tx_count = lengths.tx_index.to_usize();
    let frozen_h = frozen_height(lengths.height.to_usize());
    if frozen_h == 0 {
        return Ok(0);
    }
    let tx_end = vecs
        .transactions
        .first_tx_index
        .collect_one_at(frozen_h)
        .data()?
        .to_usize()
        .min(tx_count);
    Ok(tx_end as u32)
}

fn check_sorted_unique(entries: &[(u64, u32)]) -> Result<()> {
    if cfg!(debug_assertions) {
        for pair in entries.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(Error::Internal("Txid prefix collision"));
            }
        }
    }
    Ok(())
}

fn push_varint(mut v: u32, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn read_varint(bytes: &[u8], pos: &mut usize) -> u32 {
    let b = bytes[*pos];
    *pos += 1;
    if b < 0x80 {
        return u32::from(b);
    }
    let mut val = u32::from(b & 0x7f);
    let mut shift = 7u32;
    loop {
        let b = bytes[*pos];
        *pos += 1;
        val |= u32::from(b & 0x7f) << shift;
        if b < 0x80 {
            return val;
        }
        shift += 7;
    }
}

fn stripe_counts_for(lengths: &Lengths) -> ByAddrType<usize> {
    ByAddrType::from_fn(|id| {
        (u32::from(lengths.to_type_index(id.output_type())) as usize)
            .div_ceil(ADDR_STRIPE_WIDTH)
            .max(1)
    })
}

/// Collects the tiny set of transactions (if any) with > 65,535 outputs; all others encode
/// their exact vout directly in `UtxoKey::low_vout()`.
pub(super) fn collect_big_txs(
    vecs: &Vecs,
    lengths: &Lengths,
    exit: &Exit,
) -> Option<FxHashMap<TxIndex, TxOutIndex>> {
    let tx_count = lengths.tx_index.to_usize();
    let txout_end = lengths.txout_index.to_usize();
    let mut big_txs: FxHashMap<TxIndex, TxOutIndex> = FxHashMap::default();
    if tx_count == 0 {
        return Some(big_txs);
    }

    let first_txout = &vecs.transactions.first_txout_index;
    let num_chunks = tx_count.div_ceil(BIG_TX_CHUNK_TXS);
    let per_chunk: Vec<Vec<(TxIndex, TxOutIndex)>> = (0..num_chunks)
        .into_par_iter()
        .map(|c| {
            let mut found = Vec::new();
            if exit.is_shutting_down() {
                return found;
            }
            let start = c * BIG_TX_CHUNK_TXS;
            let end = ((c + 1) * BIG_TX_CHUNK_TXS).min(tx_count);
            let next_after = if end < tx_count {
                first_txout
                    .collect_one_at(end)
                    .expect("first_txout_index boundary")
                    .to_usize()
            } else {
                txout_end
            };
            let mut prev_first: Option<usize> = None;
            let mut prev_tx = start as u32;
            first_txout.for_each_range_at(start, end, |first| {
                let cur = first.to_usize();
                if let Some(p) = prev_first {
                    if cur - p > usize::from(u16::MAX) {
                        found.push((TxIndex::from(prev_tx), TxOutIndex::from(p)));
                    }
                    prev_tx += 1;
                }
                prev_first = Some(cur);
            });
            if let Some(p) = prev_first
                && next_after - p > usize::from(u16::MAX)
            {
                found.push((TxIndex::from(prev_tx), TxOutIndex::from(p)));
            }
            found
        })
        .collect();

    if exit.is_shutting_down() {
        return None;
    }
    for chunk in per_chunk {
        for (tx, first) in chunk {
            big_txs.insert(tx, first);
        }
    }
    Some(big_txs)
}

struct A2uSpool {
    path: PathBuf,
    file: File,
    next_offset: u64,
    stripes: Vec<Vec<(u64, u32)>>,
}

impl A2uSpool {
    const RECORD_SIZE: usize = 12;

    fn create(path: PathBuf, num_stripes: usize) -> io::Result<Self> {
        let file = open_nocache_rw(&path)?;
        Ok(Self {
            path,
            file,
            next_offset: 0,
            stripes: vec![Vec::new(); num_stripes],
        })
    }

    fn append_chunk(&mut self, stripe: usize, entries: &[(u32, u32, u32)]) -> io::Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let byte_len = entries.len() * Self::RECORD_SIZE;
        let mut bytes = Vec::with_capacity(byte_len);
        for &(ai, ti, vout) in entries {
            bytes.extend_from_slice(&ai.to_le_bytes());
            bytes.extend_from_slice(&ti.to_le_bytes());
            bytes.extend_from_slice(&vout.to_le_bytes());
        }
        let offset = self.next_offset;
        self.next_offset += byte_len as u64;
        self.stripes[stripe].push((offset, byte_len as u32));
        self.file.write_all_at(&bytes, offset)
    }

    fn read_stripe(
        &self,
        stripe: usize,
        out: &mut Vec<(u32, u32, u32)>,
        raw: &mut Vec<u8>,
    ) -> io::Result<()> {
        out.clear();
        let chunks = &self.stripes[stripe];
        let total_bytes: usize = chunks.iter().map(|&(_, len)| len as usize).sum();
        out.reserve(total_bytes / Self::RECORD_SIZE);
        for &(offset, byte_len) in chunks {
            let byte_len = byte_len as usize;
            raw.resize(byte_len, 0);
            self.file.read_exact_at(raw, offset)?;
            for chunk in raw.as_chunks::<{ Self::RECORD_SIZE }>().0 {
                out.push((
                    u32::from_le_bytes(chunk[0..4].try_into().expect("4-byte a")),
                    u32::from_le_bytes(chunk[4..8].try_into().expect("4-byte b")),
                    u32::from_le_bytes(chunk[8..12].try_into().expect("4-byte c")),
                ));
            }
        }
        Ok(())
    }

    fn remove_file(self) {
        let path = self.path;
        drop(self.file);
        let _ = fs::remove_file(path);
    }
}

/// Striped external sorter for `a2u0..7`, fed either inline during Pass 2C-5 (`deferred_h2i`)
/// or by the standalone `build_addr_unspent` fallback.
pub(super) struct A2uSpooler {
    stripe_counts: ByAddrType<usize>,
    spools: ByAddrType<A2uSpool>,
    bufs: ByAddrType<Vec<Vec<(u32, u32, u32)>>>,
    live: usize,
}

impl A2uSpooler {
    pub(super) fn new(tmp_dir: &Path, lengths: &Lengths) -> Result<Self> {
        let stripe_counts = stripe_counts_for(lengths);
        let spools = ByAddrType::try_from_fn(|id| {
            let n = *id.select(&stripe_counts);
            A2uSpool::create(tmp_dir.join(format!("a2u_{}.spool", id as usize)), n)
        })?;
        let bufs = ByAddrType::from_fn(|id| {
            let n = *id.select(&stripe_counts);
            vec![Vec::new(); n]
        });
        Ok(Self {
            stripe_counts,
            spools,
            bufs,
            live: 0,
        })
    }

    pub(super) fn push(
        &mut self,
        output_type: OutputType,
        addr_index: u32,
        tx_index: u32,
        vout: u32,
    ) -> Result<()> {
        let stripe = (addr_index >> ADDR_STRIPE_SHIFT) as usize;
        let buf = &mut self
            .bufs
            .get_mut(output_type)
            .expect("address output type")[stripe];
        buf.push((addr_index, tx_index, vout));
        if buf.len() >= A2U_CHUNK_ENTRIES {
            self.spools
                .get_mut(output_type)
                .expect("address output type")
                .append_chunk(stripe, buf)?;
            buf.clear();
        }
        self.live += 1;
        Ok(())
    }

    pub(super) fn live_count(&self) -> usize {
        self.live
    }

    pub(super) fn finish(self, stores: &Stores, exit: &Exit) -> Result<bool> {
        let Self {
            stripe_counts,
            mut spools,
            mut bufs,
            ..
        } = self;
        for &id in AddrTypeId::ALL {
            let spool = id.select_mut(&mut spools);
            for (stripe, buf) in id.select_mut(&mut bufs).iter_mut().enumerate() {
                if !buf.is_empty() {
                    spool.append_chunk(stripe, buf)?;
                    buf.clear();
                }
            }
        }
        drop(bufs);

        let spool_list = [
            (AddrTypeId::P2PK65, spools.p2pk65),
            (AddrTypeId::P2PK33, spools.p2pk33),
            (AddrTypeId::P2PKH, spools.p2pkh),
            (AddrTypeId::P2SH, spools.p2sh),
            (AddrTypeId::P2WPKH, spools.p2wpkh),
            (AddrTypeId::P2WSH, spools.p2wsh),
            (AddrTypeId::P2TR, spools.p2tr),
            (AddrTypeId::P2A, spools.p2a),
        ];

        thread::scope(|s| -> Result<bool> {
            let mut handles = Vec::with_capacity(spool_list.len());
            for (id, spool) in spool_list {
                let num_stripes = *id.select(&stripe_counts);
                handles.push(s.spawn(move || -> Result<bool> {
                    let mut ing = id
                        .select(&stores.addr_type_to_addr_index_and_unspent_outpoint)
                        .start_bulk_ingestion()?;
                    let mut entries: Vec<(u32, u32, u32)> = Vec::new();
                    let mut raw: Vec<u8> = Vec::new();
                    for stripe in 0..num_stripes {
                        if exit.is_shutting_down() {
                            spool.remove_file();
                            return Ok(false);
                        }
                        spool.read_stripe(stripe, &mut entries, &mut raw)?;
                        if entries.is_empty() {
                            continue;
                        }
                        entries.par_sort_unstable();
                        for &(ai, ti, vout) in &entries {
                            let key = AddrIndexOutPoint::from((
                                TypeIndex::from(ai),
                                OutPoint::new(TxIndex::from(ti), Vout::from(vout)),
                            ));
                            ing.write(key, Unit)?;
                        }
                    }
                    spool.remove_file();
                    if exit.is_shutting_down() {
                        return Ok(false);
                    }
                    let _lock = exit.lock();
                    ing.finish()?;
                    Ok(true)
                }));
            }
            let mut all_ok = true;
            for h in handles {
                all_ok &= h.join().unwrap()?;
            }
            Ok(all_ok)
        })
    }
}

struct StripeSpoolInner {
    file: Option<File>,
    on_disk: bool,
    buf: Vec<u8>,
}

/// One sequential delta-varint spool file per `(addr_type, stripe)` (~191 files total on mainnet,
/// well under `RLIMIT_NOFILE = 15,000`). Flushes 16 KiB-aligned `F_NOCACHE` chunks during Phase 1,
/// closes write FDs before Phase 2, and unlinks each stripe immediately after Stage 1 reads it.
struct StripeSpool {
    path: PathBuf,
    inner: Mutex<StripeSpoolInner>,
}

impl StripeSpool {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            inner: Mutex::new(StripeSpoolInner {
                file: None,
                on_disk: false,
                buf: Vec::new(),
            }),
        }
    }

    fn append_block(&self, base_tx: u32, count: u32, payload: &[u8]) -> io::Result<()> {
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        let needed = SPOOL_BLOCK_HEADER_BYTES + payload.len();
        if inner.buf.capacity() == 0 {
            inner
                .buf
                .reserve(SPOOL_WRITE_FLUSH_BYTES.max(needed) + WORKER_BLOCK_FLUSH_BYTES);
        }
        inner
            .buf
            .extend_from_slice(&(payload.len() as u32).to_le_bytes());
        inner.buf.extend_from_slice(&base_tx.to_le_bytes());
        inner.buf.extend_from_slice(&count.to_le_bytes());
        inner.buf.extend_from_slice(payload);

        if inner.buf.len() >= SPOOL_WRITE_FLUSH_BYTES {
            let aligned = inner.buf.len() & !(SPOOL_ALIGN_BYTES - 1);
            if inner.file.is_none() {
                inner.file = Some(open_nocache_rw(&self.path)?);
                inner.on_disk = true;
            }
            inner
                .file
                .as_mut()
                .unwrap()
                .write_all(&inner.buf[..aligned])?;
            let rem = inner.buf.len() - aligned;
            inner.buf.copy_within(aligned.., 0);
            inner.buf.truncate(rem);
        }
        Ok(())
    }

    fn finish_writes(&self) -> io::Result<()> {
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        if let Some(mut file) = inner.file.take() {
            if !inner.buf.is_empty() {
                file.write_all(&inner.buf)?;
            }
            inner.buf = Vec::new();
        }
        Ok(())
    }

    fn take_bytes(self) -> io::Result<Vec<u8>> {
        let inner = self.inner.into_inner().unwrap();
        if !inner.on_disk {
            return Ok(inner.buf);
        }
        let mut file = File::open(&self.path)?;
        set_nocache(&file);
        let len = file.metadata()?.len() as usize;
        let mut raw = vec![0u8; len];
        for chunk in raw.chunks_mut(SPOOL_READ_BUF_BYTES) {
            file.read_exact(chunk)?;
        }
        drop(file);
        remove_if_exists(&self.path)?;
        Ok(raw)
    }
}

struct WorkerStripeBuf {
    base_tx: u32,
    last_tx: u32,
    count: u32,
    bytes: Vec<u8>,
}

impl WorkerStripeBuf {
    fn new() -> Self {
        Self {
            base_tx: 0,
            last_tx: 0,
            count: 0,
            bytes: Vec::new(),
        }
    }

    fn push(&mut self, spool: &StripeSpool, addr_index: u32, tx_index: u32) -> io::Result<()> {
        if self.count == 0 {
            if self.bytes.capacity() == 0 {
                self.bytes.reserve(WORKER_BLOCK_FLUSH_BYTES + 16);
            }
            self.base_tx = tx_index;
            self.last_tx = tx_index;
        }
        debug_assert!(tx_index >= self.last_tx, "worker tx_index must be monotonic");
        let local = addr_index & ADDR_STRIPE_MASK;
        let delta = tx_index - self.last_tx;
        self.last_tx = tx_index;
        if delta == 0 {
            self.bytes.extend_from_slice(&[
                local as u8,
                (local >> 8) as u8,
                ((local >> 16) as u8) | 0x80,
            ]);
        } else {
            self.bytes.extend_from_slice(&[
                local as u8,
                (local >> 8) as u8,
                (local >> 16) as u8,
            ]);
            push_varint(delta, &mut self.bytes);
        }
        self.count += 1;
        if self.bytes.len() >= WORKER_BLOCK_FLUSH_BYTES {
            self.flush(spool)?;
        }
        Ok(())
    }

    fn flush(&mut self, spool: &StripeSpool) -> io::Result<()> {
        if self.count > 0 {
            spool.append_block(self.base_tx, self.count, &self.bytes)?;
            self.bytes.clear();
            self.count = 0;
        }
        Ok(())
    }
}

struct ThreadBuffers {
    stripes: ByAddrType<Vec<WorkerStripeBuf>>,
}

impl ThreadBuffers {
    fn new(stripe_counts: &ByAddrType<usize>) -> Self {
        Self {
            stripes: ByAddrType::from_fn(|id| {
                let n = *id.select(stripe_counts);
                (0..n).map(|_| WorkerStripeBuf::new()).collect()
            }),
        }
    }

    fn push(
        &mut self,
        spools: &ByAddrType<Vec<StripeSpool>>,
        addr_type: OutputType,
        addr_index: u32,
        tx_index: u32,
    ) -> io::Result<()> {
        let stripe = (addr_index >> ADDR_STRIPE_SHIFT) as usize;
        let buf = &mut self.stripes.get_mut(addr_type).unwrap()[stripe];
        let spool = &spools.get(addr_type).unwrap()[stripe];
        buf.push(spool, addr_index, tx_index)
    }

    fn flush_all(mut self, spools: &ByAddrType<Vec<StripeSpool>>) -> io::Result<()> {
        for &id in AddrTypeId::ALL {
            let type_spools = id.select(spools);
            for (stripe, buf) in id.select_mut(&mut self.stripes).iter_mut().enumerate() {
                buf.flush(&type_spools[stripe])?;
            }
        }
        Ok(())
    }
}

struct SpoolBlock {
    start: usize,
    end: usize,
    base_tx: u32,
    count: u32,
}

struct RawStripe {
    stripe: usize,
    raw: Vec<u8>,
}

fn for_each_posting(payload: &[u8], count: u32, base_tx: u32, mut f: impl FnMut(usize, u32)) {
    let mut p = 0usize;
    let mut cur_tx = base_tx;
    for _ in 0..count {
        let b0 = payload[p] as usize;
        let b1 = payload[p + 1] as usize;
        let b2 = payload[p + 2] as usize;
        p += 3;
        let local = b0 | (b1 << 8) | ((b2 & 0x7f) << 16);
        if (b2 & 0x80) == 0 {
            cur_tx += read_varint(payload, &mut p);
        }
        f(local, cur_tx);
    }
    debug_assert_eq!(p, payload.len());
}

/// Scans block headers in `raw`, counts per-address postings in parallel (Pass A),
/// prefix-sums into exclusive offsets in-place, and scatters `tx_index` into `txs` in parallel
/// (Pass B). On return, `cursors[local]` holds the exclusive end offset in `txs` for `local`.
fn decode_and_scatter_stripe(
    raw: &[u8],
    stripe_addr_len: usize,
    cursors: &mut Vec<AtomicU32>,
    txs: &mut Vec<AtomicU32>,
) -> Result<usize> {
    debug_assert!(stripe_addr_len > 0);
    if cursors.len() < stripe_addr_len {
        cursors.resize_with(stripe_addr_len, || AtomicU32::new(0));
    }
    let stripe_cursors = &mut cursors[..stripe_addr_len];
    stripe_cursors.par_iter_mut().for_each(|c| *c.get_mut() = 0);
    if raw.is_empty() {
        return Ok(0);
    }

    let mut blocks = Vec::new();
    let mut total_postings = 0usize;
    let mut pos = 0usize;
    while pos < raw.len() {
        debug_assert!(
            pos + SPOOL_BLOCK_HEADER_BYTES <= raw.len(),
            "a2t spool truncated block header"
        );
        let payload_len = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap()) as usize;
        let base_tx = u32::from_le_bytes(raw[pos + 4..pos + 8].try_into().unwrap());
        let count = u32::from_le_bytes(raw[pos + 8..pos + 12].try_into().unwrap());
        let start = pos + SPOOL_BLOCK_HEADER_BYTES;
        let end = start + payload_len;
        debug_assert!(end <= raw.len(), "a2t spool truncated block payload");
        blocks.push(SpoolBlock {
            start,
            end,
            base_tx,
            count,
        });
        total_postings += count as usize;
        pos = end;
    }
    if total_postings > u32::MAX as usize {
        return Err(Error::Internal("a2t stripe posting count exceeds u32::MAX"));
    }

    {
        let counts: &[AtomicU32] = &*stripe_cursors;
        blocks.par_iter().for_each(|block| {
            for_each_posting(
                &raw[block.start..block.end],
                block.count,
                block.base_tx,
                |local, _| {
                    counts[local].fetch_add(1, Ordering::Relaxed);
                },
            );
        });
    }

    let mut sum = 0u32;
    for c in stripe_cursors.iter_mut() {
        let slot = c.get_mut();
        let count = *slot;
        *slot = sum;
        sum += count;
    }
    debug_assert_eq!(sum as usize, total_postings);

    if txs.len() < total_postings {
        txs.resize_with(total_postings, || AtomicU32::new(0));
    }
    {
        let offsets: &[AtomicU32] = &*stripe_cursors;
        let dst_txs: &[AtomicU32] = &txs[..total_postings];
        blocks.par_iter().for_each(|block| {
            for_each_posting(
                &raw[block.start..block.end],
                block.count,
                block.base_tx,
                |local, tx| {
                    let dst = offsets[local].fetch_add(1, Ordering::Relaxed) as usize;
                    dst_txs[dst].store(tx, Ordering::Relaxed);
                },
            );
        });
    }
    debug_assert_eq!(
        stripe_cursors[stripe_addr_len - 1].load(Ordering::Relaxed) as usize,
        total_postings
    );

    Ok(total_postings)
}

impl Stores {
    /// Builds all 18 write-only serving stores (`blockhash`, `txid`, `a2u0..7`, `a2t0..7`) in
    /// sorted direct-to-bottom-level bulk ingestions + static frozen tables from `vecs` + `utxos`
    /// at `lengths`. Returns `Ok(true)` when all 18 stores are built and published, or `Ok(false)`
    /// if `exit` triggered before completion (leaving `serving_deferred` set so the next run finishes).
    pub(crate) fn bulk_build_serving(
        &mut self,
        vecs: &Vecs,
        lengths: &Lengths,
        a2u_built: bool,
        exit: &Exit,
    ) -> Result<bool> {
        let total = Instant::now();
        let tmp = TempDirGuard::create(&self.stores_dir, "bulk_tmp")?;
        let frozen_tx_end = frozen_tx_boundary(vecs, lengths)?;

        if exit.is_shutting_down() {
            return Ok(false);
        }
        self.build_blockhashes(vecs, lengths, exit)?;

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !self.build_txids(vecs, lengths, frozen_tx_end, tmp.path(), exit)? {
            return Ok(false);
        }

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !a2u_built && !self.build_addr_unspent(vecs, lengths, tmp.path(), exit)? {
            return Ok(false);
        }

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !self.build_addr_txs(vecs, lengths, frozen_tx_end, tmp.path(), exit)? {
            return Ok(false);
        }

        info!(
            "Bulk-built all 18 serving stores at height {} in {:.2?}",
            lengths.height,
            total.elapsed()
        );
        Ok(true)
    }

    fn build_blockhashes(&self, vecs: &Vecs, lengths: &Lengths, exit: &Exit) -> Result<()> {
        let t = Instant::now();
        let height_count = lengths.height.to_usize();
        let mut entries = Vec::with_capacity(height_count);
        let mut h: u32 = 0;
        vecs.blocks
            .blockhash
            .for_each_range_at(0, height_count, |hash| {
                entries.push((BlockHashPrefix::from(&hash), Height::from(h)));
                h += 1;
            });
        entries.sort_unstable_by_key(|&(k, _)| k);
        if cfg!(debug_assertions) {
            for pair in entries.windows(2) {
                if pair[0].0 == pair[1].0 {
                    return Err(Error::Internal("BlockHash prefix collision"));
                }
            }
        }
        let mut ing = self.blockhash_prefix_to_height.start_bulk_ingestion()?;
        for (k, height) in entries {
            ing.write(k, height)?;
        }
        {
            let _lock = exit.lock();
            ing.finish()?;
        }
        info!(
            "Bulk-built blockhash_prefix_to_height ({height_count} rows) in {:.2?}",
            t.elapsed()
        );
        Ok(())
    }

    fn build_txids(
        &self,
        vecs: &Vecs,
        lengths: &Lengths,
        frozen_tx_end: u32,
        tmp_dir: &Path,
        exit: &Exit,
    ) -> Result<bool> {
        let t = Instant::now();
        let tx_count = lengths.tx_index.to_usize();
        let frozen_count = frozen_tx_end as usize;

        let ingest_live = |mut live_entries: Vec<(u64, u32)>| -> Result<bool> {
            live_entries.par_sort_unstable_by_key(|&(k, _)| k);
            check_sorted_unique(&live_entries)?;
            let mut ing = self.txid_prefix_to_tx_index.start_bulk_ingestion()?;
            for (k, ti) in live_entries {
                ing.write(
                    TxidPrefix::from_store_bytes(k.to_be_bytes()),
                    TxIndex::from(ti),
                )?;
            }
            if exit.is_shutting_down() {
                return Ok(false);
            }
            let _lock = exit.lock();
            ing.finish()?;
            Ok(true)
        };

        if frozen_count == 0 {
            let mut live_entries = Vec::with_capacity(tx_count);
            let mut tx_idx: u32 = 0;
            vecs.transactions
                .txid
                .for_each_range_at(0, tx_count, |txid| {
                    let ti = TxIndex::from(tx_idx);
                    if overwritten_tx_index(ti).is_none() {
                        let key = u64::from_be_bytes(TxidPrefix::from(&txid).to_store_bytes());
                        live_entries.push((key, tx_idx));
                    }
                    tx_idx += 1;
                });
            if exit.is_shutting_down() {
                return Ok(false);
            }
            {
                let _lock = exit.lock();
                self.frozen_txids.store(None);
                remove_if_exists(&RadixTxid::path_in(&self.stores_dir))?;
            }
            if !ingest_live(live_entries)? {
                return Ok(false);
            }
            info!(
                "Bulk-built txid_prefix_to_tx_index ({tx_count} txs, live-only) in {:.2?}",
                t.elapsed()
            );
            return Ok(true);
        }

        let bucket_bits = if frozen_count >= radix_txid::RADIX24_THRESHOLD {
            24
        } else {
            16
        };

        if frozen_count <= TXID_IN_RAM_MAX {
            let mut frozen_entries = Vec::with_capacity(frozen_count);
            let mut live_entries = Vec::with_capacity(tx_count - frozen_count);
            let mut tx_idx: u32 = 0;
            vecs.transactions
                .txid
                .for_each_range_at(0, tx_count, |txid| {
                    let ti = TxIndex::from(tx_idx);
                    if overwritten_tx_index(ti).is_none() {
                        let key = u64::from_be_bytes(TxidPrefix::from(&txid).to_store_bytes());
                        if tx_idx < frozen_tx_end {
                            frozen_entries.push((key, tx_idx));
                        } else {
                            live_entries.push((key, tx_idx));
                        }
                    }
                    tx_idx += 1;
                });
            frozen_entries.par_sort_unstable_by_key(|&(k, _)| k);
            check_sorted_unique(&frozen_entries)?;
            let mut writer = RadixTxidWriter::create(&self.stores_dir, frozen_tx_end, bucket_bits)?;
            writer.write_sorted_chunk(&frozen_entries)?;
            if exit.is_shutting_down() {
                return Ok(false);
            }
            {
                let _lock = exit.lock();
                let radix = Arc::new(writer.finish()?);
                self.frozen_txids.store(Some(radix));
            }
            if !ingest_live(live_entries)? {
                return Ok(false);
            }
            info!(
                "Bulk-built txid_frozen ({frozen_count} frozen, {} live, radix-{bucket_bits}) in {:.2?}",
                tx_count - frozen_count,
                t.elapsed()
            );
            return Ok(true);
        }

        let bucket_paths: Vec<PathBuf> = (0..TXID_BUCKETS)
            .map(|b| tmp_dir.join(format!("txid_{b:03}.bin")))
            .collect();
        let mut writers: Vec<BufWriter<File>> = bucket_paths
            .iter()
            .map(|p| open_nocache_rw(p).map(|f| BufWriter::with_capacity(TXID_WRITER_BUF_BYTES, f)))
            .collect::<io::Result<_>>()?;
        let mut live_entries = Vec::with_capacity(tx_count - frozen_count);

        let mut tx_idx: u32 = 0;
        let mut write_err: Option<io::Error> = None;
        let mut aborted = false;
        let mut rec = [0u8; 12];
        vecs.transactions
            .txid
            .for_each_range_at(0, tx_count, |txid| {
                if write_err.is_some() || aborted {
                    return;
                }
                if (tx_idx as usize) & EXIT_CHECK_MASK == 0 && exit.is_shutting_down() {
                    aborted = true;
                    return;
                }
                let ti = TxIndex::from(tx_idx);
                if overwritten_tx_index(ti).is_none() {
                    let key_be = TxidPrefix::from(&txid).to_store_bytes();
                    if tx_idx < frozen_tx_end {
                        rec[..8].copy_from_slice(&key_be);
                        rec[8..12].copy_from_slice(&tx_idx.to_le_bytes());
                        let bucket = key_be[0] as usize;
                        if let Err(e) = writers[bucket].write_all(&rec) {
                            write_err = Some(e);
                        }
                    } else {
                        live_entries.push((u64::from_be_bytes(key_be), tx_idx));
                    }
                }
                tx_idx += 1;
            });
        if let Some(e) = write_err {
            return Err(e.into());
        }
        if aborted {
            return Ok(false);
        }
        for w in &mut writers {
            w.flush()?;
        }
        drop(writers);

        let mut writer = RadixTxidWriter::create(&self.stores_dir, frozen_tx_end, bucket_bits)?;
        let (raw_tx, raw_rx) = bounded::<Vec<u8>>(1);
        let (sorted_tx, sorted_rx) = bounded::<Vec<(u64, u32)>>(1);

        let completed = thread::scope(|s| -> Result<bool> {
            let bucket_paths = &bucket_paths;

            let reader = s.spawn(move || -> Result<bool> {
                for path in bucket_paths {
                    if exit.is_shutting_down() {
                        return Ok(false);
                    }
                    let mut file = File::open(path)?;
                    set_nocache(&file);
                    let len = file.metadata()?.len() as usize;
                    let mut raw = vec![0u8; len];
                    if len > 0 {
                        file.read_exact(&mut raw)?;
                    }
                    drop(file);
                    remove_if_exists(path)?;
                    if raw_tx.send(raw).is_err() {
                        return Ok(false);
                    }
                }
                Ok(true)
            });

            let sorter = s.spawn(move || -> Result<bool> {
                while let Ok(raw) = raw_rx.recv() {
                    if !raw.len().is_multiple_of(12) {
                        return Err(Error::Internal("Truncated txid spool bucket"));
                    }
                    let (chunks, _) = raw.as_chunks::<12>();
                    let mut entries: Vec<(u64, u32)> = chunks
                        .iter()
                        .map(|rec| {
                            (
                                u64::from_be_bytes(rec[0..8].try_into().unwrap()),
                                u32::from_le_bytes(rec[8..12].try_into().unwrap()),
                            )
                        })
                        .collect();
                    drop(raw);
                    entries.par_sort_unstable_by_key(|&(k, _)| k);
                    check_sorted_unique(&entries)?;
                    if sorted_tx.send(entries).is_err() {
                        return Ok(false);
                    }
                }
                Ok(true)
            });

            let mut write_err: Option<Error> = None;
            let mut written_buckets = 0usize;
            while let Ok(entries) = sorted_rx.recv() {
                if exit.is_shutting_down() {
                    break;
                }
                if let Err(err) = writer.write_sorted_chunk(&entries) {
                    write_err = Some(err.into());
                    break;
                }
                written_buckets += 1;
            }
            drop(sorted_rx);

            let reader_res = reader.join().unwrap();
            let sorter_res = sorter.join().unwrap();

            if let Some(err) = write_err {
                return Err(err);
            }
            let sorter_ok = sorter_res?;
            let reader_ok = reader_res?;
            Ok(!exit.is_shutting_down()
                && reader_ok
                && sorter_ok
                && written_buckets == TXID_BUCKETS)
        })?;

        if !completed || exit.is_shutting_down() {
            return Ok(false);
        }
        {
            let _lock = exit.lock();
            let radix = Arc::new(writer.finish()?);
            self.frozen_txids.store(Some(radix));
        }
        if !ingest_live(live_entries)? {
            return Ok(false);
        }
        info!(
            "Bulk-built txid_frozen ({frozen_count} frozen, {} live, radix-{bucket_bits}) in {:.2?}",
            tx_count - frozen_count,
            t.elapsed()
        );
        Ok(true)
    }

    fn build_addr_unspent(
        &self,
        vecs: &Vecs,
        lengths: &Lengths,
        tmp_dir: &Path,
        exit: &Exit,
    ) -> Result<bool> {
        let t = Instant::now();
        let Some(big_txs) = collect_big_txs(vecs, lengths, exit) else {
            return Ok(false);
        };
        let mut a2u = A2uSpooler::new(tmp_dir, lengths)?;
        for (seen, item) in self.utxos.entries.range::<UtxoKey>(..).enumerate() {
            if (seen & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                return Ok(false);
            }
            let (key, utxo) = item?;
            let output_type = utxo.output_type();
            if !output_type.is_addr() {
                continue;
            }
            let tx_index = utxo.tx_index();
            let vout = if let Some(&first) = big_txs.get(&tx_index) {
                (utxo.txout_index().to_usize() - first.to_usize()) as u32
            } else {
                key.low_vout()
            };
            a2u.push(
                output_type,
                u32::from(utxo.type_index()),
                u32::from(tx_index),
                vout,
            )?;
        }
        drop(big_txs);
        let live = a2u.live_count();
        if !a2u.finish(self, exit)? {
            return Ok(false);
        }

        info!(
            "Bulk-built a2u0..7 ({live} live address UTXOs) in {:.2?}",
            t.elapsed()
        );
        Ok(true)
    }

    fn build_addr_txs(
        &self,
        vecs: &Vecs,
        lengths: &Lengths,
        frozen_tx_end: u32,
        tmp_dir: &Path,
        exit: &Exit,
    ) -> Result<bool> {
        let t = Instant::now();
        let tx_count = lengths.tx_index.to_usize();
        let txout_end = lengths.txout_index.to_usize();
        let txin_end = lengths.txin_index.to_usize();

        let stripe_counts = stripe_counts_for(lengths);
        let mut spools = ByAddrType::from_fn(|id| {
            let n = *id.select(&stripe_counts);
            (0..n)
                .map(|s| {
                    StripeSpool::new(tmp_dir.join(format!("a2t_{}_s{s:03}.spool", id as usize)))
                })
                .collect::<Vec<_>>()
        });

        let completed = thread::scope(|s| -> Result<bool> {
            let worker_count = if tx_count >= 100_000 {
                thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 6))
            } else {
                1
            };
            let tx_step = tx_count.div_ceil(worker_count).max(1);

            let mut out_handles = Vec::with_capacity(worker_count);
            let mut in_handles = Vec::with_capacity(worker_count);

            for w in 0..worker_count {
                let tx_start = w * tx_step;
                if tx_start >= tx_count {
                    break;
                }
                let tx_end = ((w + 1) * tx_step).min(tx_count);
                let out_start = vecs
                    .transactions
                    .first_txout_index
                    .collect_one_at(tx_start)
                    .map_or(0, |v| v.to_usize());
                let out_end = if tx_end < tx_count {
                    vecs.transactions
                        .first_txout_index
                        .collect_one_at(tx_end)
                        .map_or(txout_end, |v| v.to_usize())
                } else {
                    txout_end
                };
                let in_start = vecs
                    .transactions
                    .first_txin_index
                    .collect_one_at(tx_start)
                    .map_or(0, |v| v.to_usize());
                let in_end = if tx_end < tx_count {
                    vecs.transactions
                        .first_txin_index
                        .collect_one_at(tx_end)
                        .map_or(txin_end, |v| v.to_usize())
                } else {
                    txin_end
                };

                let spools_ref = &spools;
                let stripe_counts_ref = &stripe_counts;
                out_handles.push(s.spawn(move || -> Result<bool> {
                    let mut bufs = ThreadBuffers::new(stripe_counts_ref);
                    let mut first_cur = vecs
                        .transactions
                        .first_txout_index
                        .range_cursor_at(tx_start + 1, tx_end);
                    let mut otype_cur = vecs.outputs.output_type.range_cursor_at(out_start, out_end);
                    let mut tidx_cur = vecs.outputs.type_index.range_cursor_at(out_start, out_end);
                    let mut tx_addrs: Vec<(OutputType, u32)> = Vec::with_capacity(16);

                    let mut cur_out = out_start;
                    for tx_i in tx_start..tx_end {
                        if (tx_i & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                            return Ok(false);
                        }
                        let end = if tx_i + 1 < tx_end {
                            first_cur.next().map_or(out_end, |v| v.to_usize())
                        } else {
                            out_end
                        };
                        let count = end - cur_out;
                        cur_out = end;
                        tx_addrs.clear();
                        for _ in 0..count {
                            let ot = otype_cur.next().data()?;
                            if ot.is_addr() {
                                let ti = tidx_cur.next().data()?;
                                tx_addrs.push((ot, u32::from(ti)));
                            } else {
                                tidx_cur.advance(1);
                            }
                        }
                        if tx_addrs.len() > 1 {
                            tx_addrs.sort_unstable();
                            tx_addrs.dedup();
                        }
                        let tx_u32 = tx_i as u32;
                        for &(ot, ai) in &tx_addrs {
                            bufs.push(spools_ref, ot, ai, tx_u32)?;
                        }
                    }
                    bufs.flush_all(spools_ref)?;
                    Ok(true)
                }));

                in_handles.push(s.spawn(move || -> Result<bool> {
                    if in_start >= in_end {
                        return Ok(true);
                    }
                    let mut bufs = ThreadBuffers::new(stripe_counts_ref);
                    let mut tx_cur = vecs.inputs.tx_index.range_cursor_at(in_start, in_end);
                    let mut row_cur = vecs.inputs.row.range_cursor_at(in_start, in_end);
                    let mut ti_cur = vecs.inputs.type_index.range_cursor_at(in_start, in_end);
                    let mut tx_addrs: Vec<(OutputType, u32)> = Vec::with_capacity(16);
                    let mut cur_tx: Option<u32> = None;

                    for i in in_start..in_end {
                        if (i & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                            return Ok(false);
                        }
                        let ot = row_cur.next().data()?.output_type;
                        if !ot.is_addr() {
                            tx_cur.advance(1);
                            ti_cur.advance(1);
                            continue;
                        }
                        let tx = u32::from(tx_cur.next().data()?);
                        let ai = u32::from(ti_cur.next().data()?);
                        if cur_tx != Some(tx) {
                            if let Some(prev) = cur_tx {
                                if tx_addrs.len() > 1 {
                                    tx_addrs.sort_unstable();
                                    tx_addrs.dedup();
                                }
                                for &(prev_ot, prev_ai) in &tx_addrs {
                                    bufs.push(spools_ref, prev_ot, prev_ai, prev)?;
                                }
                                tx_addrs.clear();
                            }
                            cur_tx = Some(tx);
                        }
                        tx_addrs.push((ot, ai));
                    }
                    if let Some(prev) = cur_tx {
                        if tx_addrs.len() > 1 {
                            tx_addrs.sort_unstable();
                            tx_addrs.dedup();
                        }
                        for &(prev_ot, prev_ai) in &tx_addrs {
                            bufs.push(spools_ref, prev_ot, prev_ai, prev)?;
                        }
                    }
                    bufs.flush_all(spools_ref)?;
                    Ok(true)
                }));
            }

            let mut all_ok = true;
            for h in out_handles {
                all_ok &= h.join().unwrap()?;
            }
            for h in in_handles {
                all_ok &= h.join().unwrap()?;
            }
            Ok(all_ok)
        })?;

        if !completed {
            return Ok(false);
        }

        for &id in AddrTypeId::ALL {
            for spool in id.select(&spools) {
                spool.finish_writes()?;
            }
        }

        let mut cursors: Vec<AtomicU32> = Vec::new();
        let mut txs: Vec<AtomicU32> = Vec::new();
        for &id in AddrTypeId::ALL {
            if exit.is_shutting_down() {
                return Ok(false);
            }
            let type_spools = std::mem::take(id.select_mut(&mut spools));
            let total_addrs = u32::from(lengths.to_type_index(id.output_type())) as usize;
            let mut ing = id
                .select(&self.addr_type_to_addr_index_and_tx_index)
                .start_bulk_ingestion()?;
            if frozen_tx_end == 0 || total_addrs == 0 {
                if total_addrs > 0 {
                    let mut slot_txs = Vec::new();
                    for (stripe, spool) in type_spools.into_iter().enumerate() {
                        if exit.is_shutting_down() {
                            return Ok(false);
                        }
                        let raw = spool.take_bytes()?;
                        if raw.is_empty() {
                            continue;
                        }
                        let stripe_start = stripe * ADDR_STRIPE_WIDTH;
                        let stripe_end = ((stripe + 1) * ADDR_STRIPE_WIDTH).min(total_addrs);
                        let stripe_addr_len = stripe_end - stripe_start;
                        let total_postings = decode_and_scatter_stripe(
                            &raw,
                            stripe_addr_len,
                            &mut cursors,
                            &mut txs,
                        )?;
                        if total_postings == 0 {
                            continue;
                        }
                        let scatter = Scatter {
                            ends: &cursors[..stripe_addr_len],
                            txs: &txs[..total_postings],
                        };
                        for local in 0..stripe_addr_len {
                            scatter.sorted_slot(local, &mut slot_txs);
                            if slot_txs.is_empty() {
                                continue;
                            }
                            let addr_idx = TypeIndex::from((stripe_start + local) as u32);
                            for &tx in &slot_txs {
                                ing.write(
                                    AddrIndexTxIndex::from((addr_idx, TxIndex::from(tx))),
                                    Unit,
                                )?;
                            }
                        }
                    }
                }
                if exit.is_shutting_down() {
                    return Ok(false);
                }
                let _lock = exit.lock();
                id.select(&self.frozen_a2t).store(None);
                remove_if_exists(&DenseA2t::path_in(&self.stores_dir, id))?;
                ing.finish()?;
            } else {
                let mut writer = DenseA2tWriter::create(
                    &self.stores_dir,
                    id,
                    frozen_tx_end,
                    total_addrs as u32,
                )?;
                let (tx_raw, rx_raw) = bounded::<RawStripe>(1);
                let (tx_done, rx_done) = bounded::<EncodedStripe>(1);
                let cursors_ref = &mut cursors;
                let txs_ref = &mut txs;

                let completed = thread::scope(|s| -> Result<bool> {
                    let reader_handle = s.spawn(move || -> Result<bool> {
                        for (stripe, spool) in type_spools.into_iter().enumerate() {
                            if exit.is_shutting_down() {
                                return Ok(false);
                            }
                            let raw = spool.take_bytes()?;
                            if tx_raw.send(RawStripe { stripe, raw }).is_err() {
                                return Ok(false);
                            }
                        }
                        Ok(true)
                    });

                    let compute_handle = s.spawn(move || -> Result<bool> {
                        for RawStripe { stripe, raw } in rx_raw {
                            let stripe_start = stripe * ADDR_STRIPE_WIDTH;
                            let stripe_end = ((stripe + 1) * ADDR_STRIPE_WIDTH).min(total_addrs);
                            let stripe_addr_len = stripe_end - stripe_start;
                            let total_postings = decode_and_scatter_stripe(
                                &raw,
                                stripe_addr_len,
                                cursors_ref,
                                txs_ref,
                            )?;
                            // Free raw spool bytes before allocating LZ4 compressed output chunks.
                            drop(raw);
                            let encoded = encode_stripe_from_scatter(
                                stripe_start,
                                stripe_end,
                                Scatter {
                                    ends: &cursors_ref[..stripe_addr_len],
                                    txs: &txs_ref[..total_postings],
                                },
                                frozen_tx_end,
                            );
                            if tx_done.send(encoded).is_err() {
                                return Ok(false);
                            }
                        }
                        Ok(true)
                    });

                    let write_res: Result<()> = (|| {
                        for encoded in rx_done.iter() {
                            writer.write_encoded_stripe(encoded, &mut ing)?;
                        }
                        Ok(())
                    })();
                    drop(rx_done);
                    let reader_res = reader_handle.join().unwrap();
                    let compute_res = compute_handle.join().unwrap();
                    write_res?;
                    let reader_ok = reader_res?;
                    let compute_ok = compute_res?;
                    Ok(reader_ok && compute_ok)
                })?;

                if !completed || exit.is_shutting_down() {
                    return Ok(false);
                }
                let _lock = exit.lock();
                let dense = Arc::new(writer.finish()?);
                id.select(&self.frozen_a2t).store(Some(dense));
                ing.finish()?;
            }
        }

        info!("Bulk-built a2t0..7 in {:.2?}", t.elapsed());
        Ok(true)
    }
}
