use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
};

use bitview_primitives::{AddrTypeId, TypeIndex};
use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_store::{BulkIngestion, set_nocache};
use brk_types::{TxIndex, Unit};
use rayon::prelude::*;

use super::AddrIndexTxIndex;

const MAGIC: &[u8; 8] = b"BVA2T002";
const FORMAT_VERSION: u32 = 2;
const HEADER_SIZE: u64 = 48;
const BLOCK_SHIFT: u32 = 9;
const BLOCK_ADDRS: usize = 1 << BLOCK_SHIFT; // 512 addresses per LZ4 block
const BLOCKS_PER_CHUNK: usize = 64;
const MAX_INLINE_TXS: usize = 254;
const OVERFLOW_MARKER: u8 = 255;
const OVERFLOW_CHUNK_TXS: usize = 4096;
const BLOCK_SPAN_BYTES: u64 = 12;
const OVERFLOW_DIR_ENTRY_BYTES: u64 = 16;
const STACK_READ_BYTES: usize = 8192;
const OVERFLOW_HEAD_READ_BYTES: usize = 4096;
/// Max valid 512-addr inline block is ~651 KiB uncompressed (512 + 4 + 511*6 + 512*253*5).
const MAX_INLINE_BLOCK_UNCOMPRESSED: usize = 1024 * 1024;
const MAX_INLINE_BLOCK_COMPRESSED: usize = 1_100_000;
/// Max valid 4096-tx overflow chunk is ~20 KiB uncompressed (2 + 4095*5).
const MAX_OVERFLOW_CHUNK_UNCOMPRESSED: usize = 32 * 1024;
const MAX_OVERFLOW_CHUNK_COMPRESSED: usize = 40 * 1024;
const WRITE_BUF_BYTES: usize = 4 * 1024 * 1024;
const WRITE_ALIGN_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy)]
struct OverflowEntry {
    offset: u64,
    addr_index: u32,
    byte_len: u32,
}

struct OverflowIndex {
    first_txs: Vec<u32>,
    chunk_offsets: Vec<u32>,
}

/// Dense `addr_index`-indexed LZ4-compressed posting file for all frozen address histories
/// (`tx_index < frozen_tx_end`) of one [`AddrTypeId`], including whale (`> 254` frozen txs)
/// addresses stored in chunked overflow records.
///
/// Layout:
/// - `[0..48)`: header (`magic`, `version`, `frozen_tx_end`, `frozen_addr_count`, `num_blocks`,
///   `overflow_count`, `reserved`, `table_offset`, `overflow_dir_offset`).
/// - `[48..table_offset)`: LZ4-compressed 512-address inline blocks and chunked whale overflow
///   records written sequentially stripe-by-stripe.
/// - `[table_offset..overflow_dir_offset)`: `num_blocks` `(offset: u64 LE, byte_len: u32 LE)`
///   spans for the 512-address inline blocks.
/// - `[overflow_dir_offset..file_len)`: sorted `overflow_count` `(addr_index: u32 LE,
///   offset: u64 LE, byte_len: u32 LE)` entries for whale addresses.
///
/// Within each uncompressed 512-addr block of `L <= 512` addresses:
/// - `counts: [u8; L]` (`0` = no frozen txs, `1..=254` = inline count, `255` = whale in overflow)
/// - `base_tx: u32` (LE; `t_0` of the first inline address, or 0)
/// - `first_deltas`: zigzag LEB128 deltas `t_0[i] - prev_t_0` for each inline slot after the first
/// - `extra_deltas`: unsigned LEB128 deltas `t_j - t_{j-1}` for each inline slot with `counts[i] >= 2`
///
/// Within each whale overflow record:
/// - `num_chunks: u32 LE` (`>= 1`)
/// - `first_txs: [u32 LE; num_chunks]` (first `tx_index` of each <= 4096-tx chunk, strictly ascending)
/// - `chunk_offsets: [u32 LE; num_chunks + 1]` (relative byte offsets of each LZ4-compressed chunk)
/// - `chunks`: each decompresses to `(count: u16 LE)` followed by `count - 1` unsigned LEB128 deltas.
pub(crate) struct DenseA2t {
    file: File,
    file_len: u64,
    frozen_tx_end: u32,
    frozen_addr_count: u32,
    table_offset: u64,
    overflow_dir: Vec<OverflowEntry>,
}

impl DenseA2t {
    pub(crate) fn path_in(stores_dir: &Path, id: AddrTypeId) -> PathBuf {
        stores_dir.join(format!("a2t_frozen_{}.bin", id as usize))
    }

    pub(crate) fn open_if_exists(stores_dir: &Path, id: AddrTypeId) -> Result<Option<Self>> {
        let path = Self::path_in(stores_dir, id);
        let file = match File::open(&path) {
            Ok(f) => f,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err.into()),
        };
        Self::from_file(file).map(Some)
    }

    fn from_file(file: File) -> Result<Self> {
        let file_len = file.metadata()?.len();
        if file_len < HEADER_SIZE {
            return Err(Error::InvalidData("a2t_frozen header truncated"));
        }
        let mut hdr = [0u8; HEADER_SIZE as usize];
        file.read_exact_at(&mut hdr, 0)?;
        if &hdr[..8] != MAGIC {
            return Err(Error::InvalidData("a2t_frozen magic mismatch"));
        }
        let version = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
        if version != FORMAT_VERSION {
            return Err(Error::InvalidData("a2t_frozen version mismatch"));
        }
        let frozen_tx_end = u32::from_le_bytes(hdr[12..16].try_into().unwrap());
        let frozen_addr_count = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
        let num_blocks = u32::from_le_bytes(hdr[20..24].try_into().unwrap());
        let overflow_count = u32::from_le_bytes(hdr[24..28].try_into().unwrap());
        let table_offset = u64::from_le_bytes(hdr[32..40].try_into().unwrap());
        let overflow_dir_offset = u64::from_le_bytes(hdr[40..48].try_into().unwrap());

        let expected_blocks = frozen_addr_count.div_ceil(BLOCK_ADDRS as u32);
        let table_bytes = u64::from(num_blocks) * BLOCK_SPAN_BYTES;
        let overflow_dir_bytes = u64::from(overflow_count) * OVERFLOW_DIR_ENTRY_BYTES;
        if num_blocks != expected_blocks
            || table_offset < HEADER_SIZE
            || table_offset.checked_add(table_bytes) != Some(overflow_dir_offset)
            || overflow_dir_offset.checked_add(overflow_dir_bytes) != Some(file_len)
        {
            return Err(Error::InvalidData("a2t_frozen layout mismatch"));
        }

        let mut overflow_dir = Vec::with_capacity(overflow_count as usize);
        if overflow_count > 0 {
            let mut raw = vec![0u8; overflow_dir_bytes as usize];
            file.read_exact_at(&mut raw, overflow_dir_offset)?;
            let mut prev_addr: Option<u32> = None;
            for chunk in raw.as_chunks::<{ OVERFLOW_DIR_ENTRY_BYTES as usize }>().0 {
                let addr_index = u32::from_le_bytes(chunk[0..4].try_into().unwrap());
                let offset = u64::from_le_bytes(chunk[4..12].try_into().unwrap());
                let byte_len = u32::from_le_bytes(chunk[12..16].try_into().unwrap());
                if addr_index >= frozen_addr_count
                    || prev_addr.is_some_and(|prev| addr_index <= prev)
                    || byte_len < 16
                    || offset < HEADER_SIZE
                    || offset
                        .checked_add(u64::from(byte_len))
                        .is_none_or(|end| end > table_offset)
                {
                    return Err(Error::InvalidData("a2t_frozen corrupt overflow directory"));
                }
                prev_addr = Some(addr_index);
                overflow_dir.push(OverflowEntry {
                    offset,
                    addr_index,
                    byte_len,
                });
            }
        }

        Ok(Self {
            file,
            file_len,
            frozen_tx_end,
            frozen_addr_count,
            table_offset,
            overflow_dir,
        })
    }

    pub(crate) fn frozen_tx_end(&self) -> u32 {
        self.frozen_tx_end
    }

    pub(crate) fn file_len(&self) -> u64 {
        self.file_len
    }

    fn find_overflow(&self, addr_index: u32) -> Option<OverflowEntry> {
        self.overflow_dir
            .binary_search_by_key(&addr_index, |e| e.addr_index)
            .ok()
            .map(|i| self.overflow_dir[i])
    }

    fn get_inline_txs(&self, addr_index: u32) -> Result<Vec<u32>> {
        let block_id = addr_index >> BLOCK_SHIFT;
        let slot = (addr_index as usize) & (BLOCK_ADDRS - 1);
        let block_start = (block_id as usize) << BLOCK_SHIFT;
        let block_len = (self.frozen_addr_count as usize - block_start).min(BLOCK_ADDRS);

        let mut span_buf = [0u8; BLOCK_SPAN_BYTES as usize];
        self.file.read_exact_at(
            &mut span_buf,
            self.table_offset + u64::from(block_id) * BLOCK_SPAN_BYTES,
        )?;
        let start = u64::from_le_bytes(span_buf[0..8].try_into().unwrap());
        let byte_len = u32::from_le_bytes(span_buf[8..12].try_into().unwrap()) as usize;
        if start < HEADER_SIZE
            || !(4..=MAX_INLINE_BLOCK_COMPRESSED).contains(&byte_len)
            || start
                .checked_add(byte_len as u64)
                .is_none_or(|end| end > self.table_offset)
        {
            return Err(Error::InvalidData("a2t_frozen corrupt block span"));
        }

        let mut stack_buf = [0u8; STACK_READ_BYTES];
        let mut heap_buf;
        let slice: &mut [u8] = if byte_len <= STACK_READ_BYTES {
            &mut stack_buf[..byte_len]
        } else {
            heap_buf = vec![0u8; byte_len];
            &mut heap_buf
        };
        self.file.read_exact_at(slice, start)?;

        let raw = lz4_decompress_bounded(slice, MAX_INLINE_BLOCK_UNCOMPRESSED)?;
        decode_slot(&raw, block_len, slot)
    }

    fn load_overflow_index(&self, entry: OverflowEntry) -> Result<OverflowIndex> {
        let head_len = (entry.byte_len as usize).min(OVERFLOW_HEAD_READ_BYTES);
        let mut head = [0u8; OVERFLOW_HEAD_READ_BYTES];
        self.file
            .read_exact_at(&mut head[..head_len], entry.offset)?;

        let num_chunks = u32::from_le_bytes(head[0..4].try_into().unwrap()) as usize;
        let index_bytes_u64 = 4u64
            .checked_add((num_chunks as u64).saturating_mul(8))
            .and_then(|v| v.checked_add(4))
            .ok_or(Error::InvalidData("a2t_frozen overflow index overflow"))?;
        if num_chunks == 0 || index_bytes_u64 > u64::from(entry.byte_len) {
            return Err(Error::InvalidData("a2t_frozen corrupt overflow header"));
        }
        let index_bytes = index_bytes_u64 as usize;

        let mut heap_index;
        let body: &[u8] = if index_bytes <= head_len {
            &head[4..index_bytes]
        } else {
            heap_index = vec![0u8; index_bytes - 4];
            self.file.read_exact_at(&mut heap_index, entry.offset + 4)?;
            &heap_index
        };

        let first_txs_end = num_chunks * 4;
        let mut first_txs = Vec::with_capacity(num_chunks);
        let mut prev_tx: Option<u32> = None;
        for &chunk in body[..first_txs_end].as_chunks::<4>().0 {
            let tx = u32::from_le_bytes(chunk);
            if prev_tx.is_some_and(|prev| tx <= prev) {
                return Err(Error::InvalidData("a2t_frozen non-monotonic overflow index"));
            }
            prev_tx = Some(tx);
            first_txs.push(tx);
        }

        let mut chunk_offsets = Vec::with_capacity(num_chunks + 1);
        for &chunk in body[first_txs_end..].as_chunks::<4>().0 {
            chunk_offsets.push(u32::from_le_bytes(chunk));
        }
        if chunk_offsets[0] as usize != index_bytes || chunk_offsets[num_chunks] != entry.byte_len {
            return Err(Error::InvalidData("a2t_frozen corrupt overflow offsets"));
        }
        for pair in chunk_offsets.windows(2) {
            let len = pair[1]
                .checked_sub(pair[0])
                .ok_or(Error::InvalidData("a2t_frozen descending overflow offset"))?
                as usize;
            if !(4..=MAX_OVERFLOW_CHUNK_COMPRESSED).contains(&len) {
                return Err(Error::InvalidData("a2t_frozen corrupt overflow chunk size"));
            }
        }

        Ok(OverflowIndex {
            first_txs,
            chunk_offsets,
        })
    }

    fn read_overflow_chunk(
        &self,
        entry: OverflowEntry,
        index: &OverflowIndex,
        chunk: usize,
    ) -> Result<Vec<u32>> {
        let start = index.chunk_offsets[chunk];
        let end = index.chunk_offsets[chunk + 1];
        let byte_len = (end - start) as usize;
        let pos = entry.offset + u64::from(start);

        let mut stack_buf = [0u8; STACK_READ_BYTES];
        let mut heap_buf;
        let slice: &mut [u8] = if byte_len <= STACK_READ_BYTES {
            &mut stack_buf[..byte_len]
        } else {
            heap_buf = vec![0u8; byte_len];
            &mut heap_buf
        };
        self.file.read_exact_at(slice, pos)?;
        decode_overflow_chunk(index.first_txs[chunk], slice)
    }

    pub(crate) fn has_tx(&self, addr_index: u32, tx_index: u32) -> Result<bool> {
        if tx_index >= self.frozen_tx_end || addr_index >= self.frozen_addr_count {
            return Ok(false);
        }
        // Check the in-memory whale directory first so whales never read or decompress a 512-addr block.
        if let Some(entry) = self.find_overflow(addr_index) {
            let index = self.load_overflow_index(entry)?;
            let pos = index.first_txs.partition_point(|&t| t <= tx_index);
            if pos == 0 {
                return Ok(false);
            }
            let chunk = pos - 1;
            if index.first_txs[chunk] == tx_index {
                return Ok(true);
            }
            let txs = self.read_overflow_chunk(entry, &index, chunk)?;
            return Ok(txs.binary_search(&tx_index).is_ok());
        }
        let txs = self.get_inline_txs(addr_index)?;
        Ok(txs.binary_search(&tx_index).is_ok())
    }
}

struct ActiveFrozenIter {
    frozen: Arc<DenseA2t>,
    before: u32,
    overflow: Option<(OverflowEntry, OverflowIndex)>,
    active_chunks: usize,
    next_front_chunk: usize,
    next_back_chunk: usize,
    front_buf: Vec<u32>,
    front_pos: usize,
    back_buf: Vec<u32>,
    back_start: usize,
    back_pos: usize,
}

impl ActiveFrozenIter {
    fn load_chunk(&self, chunk: usize) -> Result<Vec<u32>> {
        let (entry, index) = self.overflow.as_ref().expect("overflow chunk source");
        let mut txs = self.frozen.read_overflow_chunk(*entry, index, chunk)?;
        if chunk + 1 == self.active_chunks && self.before < self.frozen.frozen_tx_end {
            let cut = txs.partition_point(|&t| t < self.before);
            txs.truncate(cut);
        }
        Ok(txs)
    }
}

enum LazyIterState {
    Uninit {
        frozen: Arc<DenseA2t>,
        addr_index: u32,
        before: u32,
    },
    Active(Box<ActiveFrozenIter>),
    Done,
}

/// Lazy double-ended iterator over an address's frozen txs (`< before`), covering both inline and
/// whale addresses while avoiding any file I/O when a chained live iterator already satisfies
/// `.rev().take(n)`.
pub(crate) struct LazyFrozenAddrTxIter {
    state: LazyIterState,
}

impl LazyFrozenAddrTxIter {
    pub(crate) fn new(frozen: Option<Arc<DenseA2t>>, addr_index: u32, before: u32) -> Self {
        let state = match frozen {
            Some(f) if before > 0 && addr_index < f.frozen_addr_count => LazyIterState::Uninit {
                frozen: f,
                addr_index,
                before,
            },
            _ => LazyIterState::Done,
        };
        Self { state }
    }

    fn ensure_active(&mut self) -> Result<Option<&mut ActiveFrozenIter>> {
        if matches!(self.state, LazyIterState::Uninit { .. }) {
            let LazyIterState::Uninit {
                frozen,
                addr_index,
                before,
            } = std::mem::replace(&mut self.state, LazyIterState::Done)
            else {
                unreachable!()
            };

            if let Some(entry) = frozen.find_overflow(addr_index) {
                let index = frozen.load_overflow_index(entry)?;
                let active_chunks = index.first_txs.partition_point(|&t| t < before);
                if active_chunks == 0 {
                    return Ok(None);
                }
                self.state = LazyIterState::Active(Box::new(ActiveFrozenIter {
                    frozen,
                    before,
                    overflow: Some((entry, index)),
                    active_chunks,
                    next_front_chunk: 0,
                    next_back_chunk: active_chunks,
                    front_buf: Vec::new(),
                    front_pos: 0,
                    back_buf: Vec::new(),
                    back_start: 0,
                    back_pos: 0,
                }));
            } else {
                let mut txs = frozen.get_inline_txs(addr_index)?;
                if before < frozen.frozen_tx_end {
                    let cut = txs.partition_point(|&t| t < before);
                    txs.truncate(cut);
                }
                if txs.is_empty() {
                    return Ok(None);
                }
                self.state = LazyIterState::Active(Box::new(ActiveFrozenIter {
                    frozen,
                    before,
                    overflow: None,
                    active_chunks: 0,
                    next_front_chunk: 0,
                    next_back_chunk: 0,
                    front_buf: txs,
                    front_pos: 0,
                    back_buf: Vec::new(),
                    back_start: 0,
                    back_pos: 0,
                }));
            }
        }

        match &mut self.state {
            LazyIterState::Active(active) => Ok(Some(active)),
            LazyIterState::Done => Ok(None),
            LazyIterState::Uninit { .. } => unreachable!(),
        }
    }
}

impl Iterator for LazyFrozenAddrTxIter {
    type Item = Result<TxIndex>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let active = match self.ensure_active() {
                Ok(Some(active)) => active,
                Ok(None) => return None,
                Err(e) => {
                    self.state = LazyIterState::Done;
                    return Some(Err(e));
                }
            };
            if active.front_pos < active.front_buf.len() {
                let tx = active.front_buf[active.front_pos];
                active.front_pos += 1;
                return Some(Ok(TxIndex::from(tx)));
            }
            if active.next_front_chunk < active.next_back_chunk {
                let chunk = active.next_front_chunk;
                active.next_front_chunk += 1;
                match active.load_chunk(chunk) {
                    Ok(txs) => {
                        active.front_buf = txs;
                        active.front_pos = 0;
                        continue;
                    }
                    Err(e) => {
                        self.state = LazyIterState::Done;
                        return Some(Err(e));
                    }
                }
            }
            if active.back_start < active.back_pos {
                let tx = active.back_buf[active.back_start];
                active.back_start += 1;
                return Some(Ok(TxIndex::from(tx)));
            }
            self.state = LazyIterState::Done;
            return None;
        }
    }
}

impl DoubleEndedIterator for LazyFrozenAddrTxIter {
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            let active = match self.ensure_active() {
                Ok(Some(active)) => active,
                Ok(None) => return None,
                Err(e) => {
                    self.state = LazyIterState::Done;
                    return Some(Err(e));
                }
            };
            if active.back_start < active.back_pos {
                active.back_pos -= 1;
                let tx = active.back_buf[active.back_pos];
                return Some(Ok(TxIndex::from(tx)));
            }
            if active.next_front_chunk < active.next_back_chunk {
                active.next_back_chunk -= 1;
                let chunk = active.next_back_chunk;
                match active.load_chunk(chunk) {
                    Ok(txs) => {
                        active.back_start = 0;
                        active.back_pos = txs.len();
                        active.back_buf = txs;
                        continue;
                    }
                    Err(e) => {
                        self.state = LazyIterState::Done;
                        return Some(Err(e));
                    }
                }
            }
            if active.front_pos < active.front_buf.len() {
                let tx = active.front_buf.pop().unwrap();
                return Some(Ok(TxIndex::from(tx)));
            }
            self.state = LazyIterState::Done;
            return None;
        }
    }
}

struct EncodedChunk {
    bytes: Vec<u8>,
    block_lens: Vec<u32>,
    whales: Vec<(u32, Vec<u8>)>,
    live_entries: Vec<(u32, u32)>,
}

/// Parallel-compressed LZ4 blocks, chunked whale overflow records, and live tail entries for one
/// stripe, ready to stream sequentially into [`DenseA2tWriter`] and the live `Store` ingestion.
pub(super) struct EncodedStripe {
    chunks: Vec<EncodedChunk>,
}

/// Read-only view of a stripe's counting-scatter arrays (`ends` = exclusive end offsets per local
/// address, `txs` = scattered `tx_index` postings).
#[derive(Clone, Copy)]
pub(super) struct Scatter<'a> {
    pub(super) ends: &'a [AtomicU32],
    pub(super) txs: &'a [AtomicU32],
}

impl Scatter<'_> {
    /// Writes sorted, deduplicated postings of `local` into `out`.
    pub(super) fn sorted_slot(&self, local: usize, out: &mut Vec<u32>) {
        let start = local
            .checked_sub(1)
            .map_or(0, |l| self.ends[l].load(Ordering::Relaxed) as usize);
        let end = self.ends[local].load(Ordering::Relaxed) as usize;
        out.clear();
        out.extend(self.txs[start..end].iter().map(|a| a.load(Ordering::Relaxed)));
        if out.len() > 1 {
            out.sort_unstable();
            out.dedup();
        }
    }
}

struct BlockScratch {
    raw: Vec<u8>,
    extra: Vec<u8>,
    slot_txs: Vec<u32>,
    whale_chunk: Vec<u8>,
}

impl BlockScratch {
    fn new() -> Self {
        Self {
            raw: Vec::with_capacity(4096),
            extra: Vec::with_capacity(4096),
            slot_txs: Vec::with_capacity(64),
            whale_chunk: Vec::with_capacity(16 * 1024),
        }
    }
}

/// Encodes and LZ4-compresses all 512-address blocks (and any whale overflow records) of one
/// stripe in parallel directly from `scatter`, returning compressed chunks and live tail entries
/// in strict ascending `(addr_index, tx_index)` order.
pub(super) fn encode_stripe_from_scatter(
    stripe_start_addr: usize,
    stripe_end_addr: usize,
    scatter: Scatter<'_>,
    frozen_end: u32,
) -> EncodedStripe {
    debug_assert_eq!(stripe_start_addr & (BLOCK_ADDRS - 1), 0);
    debug_assert!(stripe_start_addr < stripe_end_addr);
    let stripe_addr_len = stripe_end_addr - stripe_start_addr;
    debug_assert!(scatter.ends.len() >= stripe_addr_len);

    let block_count = stripe_addr_len.div_ceil(BLOCK_ADDRS);
    let num_chunks = block_count.div_ceil(BLOCKS_PER_CHUNK);

    let chunks: Vec<EncodedChunk> = (0..num_chunks)
        .into_par_iter()
        .map_init(BlockScratch::new, |scratch, chunk_idx| {
            let first_b = chunk_idx * BLOCKS_PER_CHUNK;
            let last_b = (first_b + BLOCKS_PER_CHUNK).min(block_count);
            let n_blocks = last_b - first_b;
            let mut chunk = EncodedChunk {
                bytes: Vec::with_capacity(n_blocks * 1024),
                block_lens: Vec::with_capacity(n_blocks),
                whales: Vec::new(),
                live_entries: Vec::new(),
            };

            for b in first_b..last_b {
                let block_base_local = b << BLOCK_SHIFT;
                let block_base_addr = (stripe_start_addr + block_base_local) as u32;
                let block_len = (stripe_addr_len - block_base_local).min(BLOCK_ADDRS);
                encode_block_from_scatter(
                    block_base_local,
                    block_base_addr,
                    block_len,
                    scatter,
                    frozen_end,
                    scratch,
                    &mut chunk,
                );
                let comp = lz4_flex::block::compress_prepend_size(&scratch.raw);
                let byte_len = u32::try_from(comp.len()).expect("block fits in u32");
                chunk.bytes.extend_from_slice(&comp);
                chunk.block_lens.push(byte_len);
            }

            chunk
        })
        .collect();

    EncodedStripe { chunks }
}

/// Streaming writer that produces one [`AddrTypeId`]'s `a2t_frozen_{id}.bin` stripe-by-stripe in
/// 16 KiB-aligned `F_NOCACHE` batches (inline LZ4 blocks + whale overflow records), while
/// forwarding only live tail (`>= frozen_tx_end`) entries to the plain live `Store` ingestion.
pub(super) struct DenseA2tWriter {
    tmp_path: PathBuf,
    final_path: PathBuf,
    file: File,
    frozen_tx_end: u32,
    frozen_addr_count: u32,
    num_blocks: u32,
    block_spans: Vec<(u64, u32)>,
    overflow_entries: Vec<OverflowEntry>,
    write_buf: Vec<u8>,
    write_pos: u64,
    finished: bool,
}

impl DenseA2tWriter {
    pub(super) fn create(
        stores_dir: &Path,
        id: AddrTypeId,
        frozen_tx_end: u32,
        frozen_addr_count: u32,
    ) -> io::Result<Self> {
        let final_path = DenseA2t::path_in(stores_dir, id);
        let tmp_path = stores_dir.join(format!("a2t_frozen_{}.bin.tmp", id as usize));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        set_nocache(&file);

        let num_blocks = frozen_addr_count.div_ceil(BLOCK_ADDRS as u32);
        // Buffer the 48-byte header placeholder at offset 0 so every streaming `F_NOCACHE` flush
        // lands on a 16 KiB boundary without APFS read-modify-write.
        let mut write_buf = Vec::with_capacity(WRITE_BUF_BYTES + WRITE_ALIGN_BYTES);
        write_buf.resize(HEADER_SIZE as usize, 0);

        Ok(Self {
            tmp_path,
            final_path,
            file,
            frozen_tx_end,
            frozen_addr_count,
            num_blocks,
            block_spans: Vec::with_capacity(num_blocks as usize),
            overflow_entries: Vec::new(),
            write_buf,
            write_pos: HEADER_SIZE,
            finished: false,
        })
    }

    /// Streams one pre-encoded stripe's compressed inline blocks and whale overflow records to
    /// `a2t_frozen_{id}.bin.tmp` and emits live tail (`>= frozen_tx_end`) entries in strict
    /// ascending `(addr_index, tx_index)` order to `live_ing`.
    pub(super) fn write_encoded_stripe(
        &mut self,
        stripe: EncodedStripe,
        live_ing: &mut BulkIngestion<'_, AddrIndexTxIndex, Unit>,
    ) -> Result<()> {
        for chunk in stripe.chunks {
            for (addr, tx) in chunk.live_entries {
                live_ing.write(
                    AddrIndexTxIndex::from((TypeIndex::from(addr), TxIndex::from(tx))),
                    Unit,
                )?;
            }

            debug_assert_eq!(
                chunk.bytes.len(),
                chunk.block_lens.iter().map(|&l| l as usize).sum::<usize>()
            );
            for block_len in chunk.block_lens {
                self.block_spans.push((self.write_pos, block_len));
                self.write_pos += u64::from(block_len);
            }
            self.write_buf.extend_from_slice(&chunk.bytes);
            if self.write_buf.len() >= WRITE_BUF_BYTES {
                flush_aligned_buf(&mut self.file, &mut self.write_buf)?;
            }

            for (addr_index, record) in chunk.whales {
                let byte_len = u32::try_from(record.len()).expect("whale overflow fits in u32");
                self.overflow_entries.push(OverflowEntry {
                    offset: self.write_pos,
                    addr_index,
                    byte_len,
                });
                self.write_pos += u64::from(byte_len);
                self.write_buf.extend_from_slice(&record);
                if self.write_buf.len() >= WRITE_BUF_BYTES {
                    flush_aligned_buf(&mut self.file, &mut self.write_buf)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<DenseA2t> {
        debug_assert!(
            Exit::is_locked(),
            "a2t_frozen published outside the exit lock"
        );
        debug_assert_eq!(self.block_spans.len(), self.num_blocks as usize);

        let table_offset = self.write_pos;
        for &(off, len) in &self.block_spans {
            self.write_buf.extend_from_slice(&off.to_le_bytes());
            self.write_buf.extend_from_slice(&len.to_le_bytes());
            if self.write_buf.len() >= WRITE_BUF_BYTES {
                flush_aligned_buf(&mut self.file, &mut self.write_buf)?;
            }
        }

        let overflow_dir_offset =
            table_offset + (self.block_spans.len() as u64) * BLOCK_SPAN_BYTES;
        for entry in &self.overflow_entries {
            self.write_buf
                .extend_from_slice(&entry.addr_index.to_le_bytes());
            self.write_buf
                .extend_from_slice(&entry.offset.to_le_bytes());
            self.write_buf
                .extend_from_slice(&entry.byte_len.to_le_bytes());
            if self.write_buf.len() >= WRITE_BUF_BYTES {
                flush_aligned_buf(&mut self.file, &mut self.write_buf)?;
            }
        }
        if !self.write_buf.is_empty() {
            self.file.write_all(&self.write_buf)?;
            self.write_buf.clear();
        }

        let overflow_count =
            u32::try_from(self.overflow_entries.len()).expect("overflow count fits in u32");
        let mut hdr = [0u8; HEADER_SIZE as usize];
        hdr[..8].copy_from_slice(MAGIC);
        hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&self.frozen_tx_end.to_le_bytes());
        hdr[16..20].copy_from_slice(&self.frozen_addr_count.to_le_bytes());
        hdr[20..24].copy_from_slice(&self.num_blocks.to_le_bytes());
        hdr[24..28].copy_from_slice(&overflow_count.to_le_bytes());
        hdr[32..40].copy_from_slice(&table_offset.to_le_bytes());
        hdr[40..48].copy_from_slice(&overflow_dir_offset.to_le_bytes());

        self.file.write_all_at(&hdr, 0)?;
        fs::rename(&self.tmp_path, &self.final_path)?;
        self.finished = true;
        // Open without F_NOCACHE so serving reads populate the OS page cache.
        let file = File::open(&self.final_path)?;
        DenseA2t::from_file(file)
    }
}

fn flush_aligned_buf(file: &mut File, buf: &mut Vec<u8>) -> io::Result<()> {
    let aligned = buf.len() & !(WRITE_ALIGN_BYTES - 1);
    if aligned > 0 {
        file.write_all(&buf[..aligned])?;
        let rem = buf.len() - aligned;
        buf.copy_within(aligned.., 0);
        buf.truncate(rem);
    }
    Ok(())
}

impl Drop for DenseA2tWriter {
    fn drop(&mut self) {
        if !self.finished {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}

fn lz4_decompress_bounded(input: &[u8], max_uncompressed: usize) -> Result<Vec<u8>> {
    let (uncompressed_len, payload) = lz4_flex::block::uncompressed_size(input)
        .map_err(|_| Error::InvalidData("a2t_frozen truncated lz4 header"))?;
    if uncompressed_len > max_uncompressed {
        return Err(Error::InvalidData("a2t_frozen uncompressed block exceeds limit"));
    }
    let mut out = vec![0u8; uncompressed_len];
    let written = lz4_flex::block::decompress_into(payload, &mut out)
        .map_err(|_| Error::InvalidData("a2t_frozen corrupt lz4 block"))?;
    if written != uncompressed_len {
        return Err(Error::InvalidData("a2t_frozen lz4 length mismatch"));
    }
    Ok(out)
}

fn put_uvarint(mut v: u64, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn put_svarint(delta: i64, out: &mut Vec<u8>) {
    let zz = ((delta << 1) ^ (delta >> 63)) as u64;
    put_uvarint(zz, out);
}

fn get_uvarint(bytes: &[u8], pos: &mut usize) -> Result<u64> {
    let mut v: u64 = 0;
    for shift in (0..35u32).step_by(7) {
        let b = *bytes
            .get(*pos)
            .ok_or(Error::InvalidData("a2t_frozen truncated varint"))?;
        *pos += 1;
        if shift == 28 && b >= 0x20 {
            return Err(Error::InvalidData("a2t_frozen varint overflow"));
        }
        v |= u64::from(b & 0x7f) << shift;
        if (b & 0x80) == 0 {
            return Ok(v);
        }
    }
    Err(Error::InvalidData("a2t_frozen varint overflow"))
}

fn get_svarint(bytes: &[u8], pos: &mut usize) -> Result<i64> {
    let zz = get_uvarint(bytes, pos)?;
    Ok(((zz >> 1) as i64) ^ (-((zz & 1) as i64)))
}

fn skip_uvarints(bytes: &[u8], pos: &mut usize, count: usize) -> Result<()> {
    for _ in 0..count {
        get_uvarint(bytes, pos)?;
    }
    Ok(())
}

fn encode_block_from_scatter(
    block_base_local: usize,
    block_base_addr: u32,
    block_len: usize,
    scatter: Scatter<'_>,
    frozen_end: u32,
    scratch: &mut BlockScratch,
    out_chunk: &mut EncodedChunk,
) {
    scratch.raw.clear();
    scratch.extra.clear();
    let mut counts = [0u8; BLOCK_ADDRS];
    let mut first_txs = [0u32; BLOCK_ADDRS];

    for slot in 0..block_len {
        scatter.sorted_slot(block_base_local + slot, &mut scratch.slot_txs);
        if scratch.slot_txs.is_empty() {
            continue;
        }

        let addr = block_base_addr + slot as u32;
        let split = scratch.slot_txs.partition_point(|&t| t < frozen_end);
        if split == 0 {
            for &tx in &scratch.slot_txs {
                out_chunk.live_entries.push((addr, tx));
            }
        } else if split > MAX_INLINE_TXS {
            counts[slot] = OVERFLOW_MARKER;
            out_chunk.whales.push((
                addr,
                encode_whale_overflow(&scratch.slot_txs[..split], &mut scratch.whale_chunk),
            ));
            for &tx in &scratch.slot_txs[split..] {
                out_chunk.live_entries.push((addr, tx));
            }
        } else {
            counts[slot] = split as u8;
            first_txs[slot] = scratch.slot_txs[0];
            if split >= 2 {
                let mut prev = scratch.slot_txs[0];
                for &tx in &scratch.slot_txs[1..split] {
                    debug_assert!(tx > prev);
                    put_uvarint(u64::from(tx - prev), &mut scratch.extra);
                    prev = tx;
                }
            }
            for &tx in &scratch.slot_txs[split..] {
                out_chunk.live_entries.push((addr, tx));
            }
        }
    }

    // 1. Counts array (`block_len` bytes).
    scratch.raw.extend_from_slice(&counts[..block_len]);

    // 2. Base `t_0` of the first inline slot.
    let mut base_tx = 0u32;
    for (&c, &t0) in counts[..block_len].iter().zip(&first_txs[..block_len]) {
        if (1..=MAX_INLINE_TXS as u8).contains(&c) {
            base_tx = t0;
            break;
        }
    }
    scratch.raw.extend_from_slice(&base_tx.to_le_bytes());

    // 3. First-tx zigzag deltas across inline slots after the first.
    let mut first_inline = true;
    let mut prev_t0 = base_tx;
    for (&c, &t0) in counts[..block_len].iter().zip(&first_txs[..block_len]) {
        if (1..=MAX_INLINE_TXS as u8).contains(&c) {
            if first_inline {
                first_inline = false;
            } else {
                let delta = i64::from(t0) - i64::from(prev_t0);
                put_svarint(delta, &mut scratch.raw);
            }
            prev_t0 = t0;
        }
    }

    // 4. Subsequent per-address tx deltas for inline slots with `count >= 2`.
    scratch.raw.extend_from_slice(&scratch.extra);
}

fn decode_slot(raw: &[u8], block_len: usize, target_slot: usize) -> Result<Vec<u32>> {
    if raw.len() < block_len + 4 {
        return Err(Error::InvalidData("a2t_frozen truncated block"));
    }
    let counts = &raw[..block_len];
    let target_count = counts[target_slot];
    if target_count == 0 {
        return Ok(Vec::new());
    }
    if target_count == OVERFLOW_MARKER {
        return Err(Error::InvalidData("a2t_frozen missing overflow entry"));
    }

    let mut pos = block_len;
    let mut cur_t0 = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap());
    pos += 4;

    // Decode `first_deltas` through `target_slot` to recover `t_0`.
    let mut first_inline = true;
    let mut target_t0 = 0u32;
    let mut remaining_inline_after = 0usize;
    let mut extras_before = 0usize;
    for (slot, &c) in counts.iter().enumerate() {
        if c == 0 || c == OVERFLOW_MARKER {
            continue;
        }
        if slot <= target_slot {
            if first_inline {
                first_inline = false;
            } else {
                let delta = get_svarint(raw, &mut pos)?;
                cur_t0 = u32::try_from(i64::from(cur_t0) + delta)
                    .map_err(|_| Error::InvalidData("a2t_frozen tx_0 out of range"))?;
            }
            if slot == target_slot {
                target_t0 = cur_t0;
            } else if c >= 2 {
                extras_before += (c - 1) as usize;
            }
        } else {
            remaining_inline_after += 1;
        }
    }

    let mut txs = Vec::with_capacity(target_count as usize);
    txs.push(target_t0);
    if target_count == 1 {
        return Ok(txs);
    }

    // Skip remaining `first_deltas` and preceding `extra_deltas`.
    skip_uvarints(raw, &mut pos, remaining_inline_after + extras_before)?;

    let mut prev = target_t0;
    for _ in 1..target_count {
        let delta = u32::try_from(get_uvarint(raw, &mut pos)?)
            .map_err(|_| Error::InvalidData("a2t_frozen inline delta overflow"))?;
        prev = prev
            .checked_add(delta)
            .ok_or(Error::InvalidData("a2t_frozen inline tx overflow"))?;
        txs.push(prev);
    }
    Ok(txs)
}

fn encode_whale_overflow(txs: &[u32], raw_chunk: &mut Vec<u8>) -> Vec<u8> {
    debug_assert!(txs.len() > MAX_INLINE_TXS);
    let num_chunks = txs.len().div_ceil(OVERFLOW_CHUNK_TXS);
    let mut first_txs = Vec::with_capacity(num_chunks);
    let mut compressed_chunks = Vec::with_capacity(num_chunks);
    let mut total_payload = 0usize;

    for chunk in txs.chunks(OVERFLOW_CHUNK_TXS) {
        let first = chunk[0];
        first_txs.push(first);
        raw_chunk.clear();
        raw_chunk.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        let mut prev = first;
        for &tx in &chunk[1..] {
            debug_assert!(tx > prev);
            put_uvarint(u64::from(tx - prev), raw_chunk);
            prev = tx;
        }
        let comp = lz4_flex::block::compress_prepend_size(raw_chunk);
        total_payload += comp.len();
        compressed_chunks.push(comp);
    }

    let index_bytes = 4 + num_chunks * 8 + 4;
    let mut out = Vec::with_capacity(index_bytes + total_payload);
    out.extend_from_slice(&(num_chunks as u32).to_le_bytes());
    for &first in &first_txs {
        out.extend_from_slice(&first.to_le_bytes());
    }
    let mut off = index_bytes as u32;
    out.extend_from_slice(&off.to_le_bytes());
    for comp in &compressed_chunks {
        off = off
            .checked_add(comp.len() as u32)
            .expect("whale overflow record fits in u32");
        out.extend_from_slice(&off.to_le_bytes());
    }
    for comp in compressed_chunks {
        out.extend_from_slice(&comp);
    }
    out
}

fn decode_overflow_chunk(first_tx: u32, compressed: &[u8]) -> Result<Vec<u32>> {
    let raw = lz4_decompress_bounded(compressed, MAX_OVERFLOW_CHUNK_UNCOMPRESSED)?;
    if raw.len() < 2 {
        return Err(Error::InvalidData("a2t_frozen truncated overflow chunk"));
    }
    let count = u16::from_le_bytes(raw[0..2].try_into().unwrap()) as usize;
    if count == 0 || count > OVERFLOW_CHUNK_TXS {
        return Err(Error::InvalidData("a2t_frozen invalid overflow chunk count"));
    }
    let mut pos = 2usize;
    let mut txs = Vec::with_capacity(count);
    let mut prev = first_tx;
    txs.push(prev);
    for _ in 1..count {
        let delta = u32::try_from(get_uvarint(&raw, &mut pos)?)
            .map_err(|_| Error::InvalidData("a2t_frozen overflow delta overflow"))?;
        prev = prev
            .checked_add(delta)
            .ok_or(Error::InvalidData("a2t_frozen overflow tx overflow"))?;
        txs.push(prev);
    }
    Ok(txs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_block_inline_empty_whale_and_nonmonotonic() {
        let frozen_end = 1_000_000u32;
        let block_len = 512usize;
        let mut txs: Vec<AtomicU32> = Vec::new();
        let mut cursors: Vec<AtomicU32> = Vec::with_capacity(block_len);
        let mut expected: Vec<Vec<u32>> = vec![Vec::new(); block_len];
        let mut expected_live: Vec<(u32, u32)> = Vec::new();
        let mut expected_whale: Vec<u32> = Vec::new();

        for (slot, exp) in expected.iter_mut().enumerate().take(block_len) {
            let addr = slot as u32;
            if slot % 17 == 0 {
                // Empty in frozen (only live tx >= frozen_end, duplicated to verify dedup).
                let live_tx = frozen_end + addr;
                txs.push(AtomicU32::new(live_tx));
                txs.push(AtomicU32::new(live_tx));
                expected_live.push((addr, live_tx));
            } else if slot == 42 {
                // Whale (> 254 frozen txs) -> routed to chunked LZ4 overflow record.
                for k in (0..300u32).rev() {
                    let t = 1000 + k * 7;
                    txs.push(AtomicU32::new(t));
                    expected_whale.push(t);
                }
                expected_whale.sort_unstable();
                txs.push(AtomicU32::new(frozen_end + 5));
                expected_live.push((addr, frozen_end + 5));
            } else if slot == 43 {
                // High-count inline address (200 frozen txs, <= 254).
                for k in (0..200u32).rev() {
                    let t = 500 + k * 11;
                    txs.push(AtomicU32::new(t));
                    exp.push(t);
                }
                exp.sort_unstable();
            } else if slot == 200 {
                // Deliberate non-monotonic t_0 jump backwards to exercise signed zigzag delta.
                let list = vec![50u32, 75, 500_000];
                for &t in list.iter().rev() {
                    txs.push(AtomicU32::new(t));
                }
                *exp = list;
            } else {
                let count = 1 + (slot % 7);
                let mut t = addr * 3 + 10;
                for k in 0..count {
                    t += (k as u32) * 19 + 1;
                    txs.push(AtomicU32::new(t));
                    exp.push(t);
                }
                // Add a live tx too to confirm cutoff at frozen_end.
                txs.push(AtomicU32::new(frozen_end + 10));
                expected_live.push((addr, frozen_end + 10));
            }
            cursors.push(AtomicU32::new(txs.len() as u32));
        }

        let scatter = Scatter {
            ends: &cursors,
            txs: &txs,
        };
        let mut scratch = BlockScratch::new();
        let mut chunk = EncodedChunk {
            bytes: Vec::new(),
            block_lens: Vec::new(),
            whales: Vec::new(),
            live_entries: Vec::new(),
        };
        encode_block_from_scatter(0, 0, block_len, scatter, frozen_end, &mut scratch, &mut chunk);

        for (slot, exp) in expected.iter().enumerate().take(block_len) {
            if slot == 42 {
                assert_eq!(scratch.raw[slot], OVERFLOW_MARKER);
            } else {
                let got = decode_slot(&scratch.raw, block_len, slot).unwrap();
                assert_eq!(&got, exp, "mismatch at slot {slot}");
            }
        }
        assert_eq!(chunk.live_entries, expected_live);
        assert_eq!(chunk.whales.len(), 1);
        assert_eq!(chunk.whales[0].0, 42);
        let record = &chunk.whales[0].1;
        let num_chunks = u32::from_le_bytes(record[0..4].try_into().unwrap()) as usize;
        assert_eq!(num_chunks, 1);
        let first_tx = u32::from_le_bytes(record[4..8].try_into().unwrap());
        let off0 = u32::from_le_bytes(record[8..12].try_into().unwrap()) as usize;
        let off1 = u32::from_le_bytes(record[12..16].try_into().unwrap()) as usize;
        let decoded_whale = decode_overflow_chunk(first_tx, &record[off0..off1]).unwrap();
        assert_eq!(decoded_whale, expected_whale);
    }
}
