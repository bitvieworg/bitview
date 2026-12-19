use std::{
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::Arc,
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
const WHALE_ENCODE_BATCH: usize = 256;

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

/// Streaming writer that produces one [`AddrTypeId`]'s `a2t_frozen_{id}.bin` stripe-by-stripe with
/// parallel Rayon LZ4 compression (inline blocks + whale overflow records), while forwarding only
/// live tail (`>= frozen_tx_end`) entries to the plain live `Store` ingestion.
pub(crate) struct DenseA2tWriter {
    tmp_path: PathBuf,
    final_path: PathBuf,
    file: File,
    frozen_tx_end: u32,
    frozen_addr_count: u32,
    num_blocks: u32,
    block_spans: Vec<(u64, u32)>,
    overflow_entries: Vec<OverflowEntry>,
    write_pos: u64,
    finished: bool,
}

impl DenseA2tWriter {
    pub(crate) fn create(
        stores_dir: &Path,
        id: AddrTypeId,
        frozen_tx_end: u32,
        frozen_addr_count: u32,
    ) -> io::Result<Self> {
        let final_path = DenseA2t::path_in(stores_dir, id);
        let tmp_path = stores_dir.join(format!("a2t_frozen_{}.bin.tmp", id as usize));
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        set_nocache(&file);
        file.seek(SeekFrom::Start(HEADER_SIZE))?;

        let num_blocks = frozen_addr_count.div_ceil(BLOCK_ADDRS as u32);
        Ok(Self {
            tmp_path,
            final_path,
            file,
            frozen_tx_end,
            frozen_addr_count,
            num_blocks,
            block_spans: Vec::with_capacity(num_blocks as usize),
            overflow_entries: Vec::new(),
            write_pos: HEADER_SIZE,
            finished: false,
        })
    }

    /// Processes one sorted, deduplicated stripe of `(addr_index << 32) | tx_index` records
    /// covering `[stripe_start_addr .. stripe_end_addr)`.
    pub(crate) fn write_stripe(
        &mut self,
        stripe_start_addr: usize,
        stripe_end_addr: usize,
        entries: &[u64],
        live_ing: &mut BulkIngestion<'_, AddrIndexTxIndex, Unit>,
    ) -> Result<()> {
        debug_assert_eq!(stripe_start_addr & (BLOCK_ADDRS - 1), 0);
        let end_addr = stripe_end_addr.min(self.frozen_addr_count as usize);
        if stripe_start_addr >= end_addr {
            return Ok(());
        }

        let first_block = stripe_start_addr >> BLOCK_SHIFT;
        let last_block_excl = end_addr.div_ceil(BLOCK_ADDRS);
        let block_count = last_block_excl - first_block;

        // Partition `entries` into per-512-address-block slices in one linear scan.
        let mut spans: Vec<(usize, usize)> = Vec::with_capacity(block_count);
        let mut pos = 0usize;
        for b in 0..block_count {
            let block_end_addr = ((first_block + b + 1) << BLOCK_SHIFT).min(end_addr) as u64;
            let start = pos;
            while pos < entries.len() && (entries[pos] >> 32) < block_end_addr {
                pos += 1;
            }
            spans.push((start, pos));
        }
        debug_assert_eq!(pos, entries.len());

        // Emit live tail (>= frozen_tx_end) entries to the plain live Store in ascending order,
        // and collect whale (> 254 frozen txs) ranges for overflow encoding below.
        let frozen_end = self.frozen_tx_end;
        let mut whale_spans: Vec<(u32, usize, usize)> = Vec::new();
        let mut e_idx = 0usize;
        while e_idx < entries.len() {
            let addr = (entries[e_idx] >> 32) as u32;
            let group_start = e_idx;
            while e_idx < entries.len() && (entries[e_idx] >> 32) as u32 == addr {
                e_idx += 1;
            }
            let group = &entries[group_start..e_idx];
            let split = group.partition_point(|&v| (v as u32) < frozen_end);
            if split < group.len() {
                let addr_type_idx = TypeIndex::from(addr);
                for &v in &group[split..] {
                    live_ing.write(
                        AddrIndexTxIndex::from((addr_type_idx, TxIndex::from(v as u32))),
                        Unit,
                    )?;
                }
            }
            if split > MAX_INLINE_TXS {
                whale_spans.push((addr, group_start, group_start + split));
            }
        }

        // Encode & LZ4-compress all 512-addr blocks in this stripe in parallel.
        let total_addrs = self.frozen_addr_count as usize;
        let compressed_blocks: Vec<Vec<u8>> = (0..block_count)
            .into_par_iter()
            .map_init(
                || Vec::with_capacity(4096),
                |raw_buf, b| {
                    let block_id = first_block + b;
                    let block_base_addr = block_id << BLOCK_SHIFT;
                    let block_len = (total_addrs - block_base_addr).min(BLOCK_ADDRS);
                    let (s, e) = spans[b];
                    encode_block(
                        block_base_addr as u32,
                        block_len,
                        &entries[s..e],
                        frozen_end,
                        raw_buf,
                    );
                    lz4_flex::block::compress_prepend_size(raw_buf)
                },
            )
            .collect();

        // Stream compressed blocks sequentially (batched 4 MiB F_NOCACHE writes).
        let mut write_buf = Vec::with_capacity(4 * 1024 * 1024);
        for block_bytes in compressed_blocks {
            let byte_len = u32::try_from(block_bytes.len()).expect("block fits in u32");
            self.block_spans.push((self.write_pos, byte_len));
            self.write_pos += u64::from(byte_len);
            write_buf.extend_from_slice(&block_bytes);
            if write_buf.len() >= 4 * 1024 * 1024 {
                self.file.write_all(&write_buf)?;
                write_buf.clear();
            }
        }

        // Encode & stream whale overflow records in bounded-RAM batches.
        for batch in whale_spans.chunks(WHALE_ENCODE_BATCH) {
            let encoded: Vec<(u32, Vec<u8>)> = batch
                .par_iter()
                .map_init(
                    || Vec::with_capacity(16 * 1024),
                    |raw_chunk, &(addr, s, e)| {
                        (addr, encode_whale_overflow(&entries[s..e], raw_chunk))
                    },
                )
                .collect();
            for (addr_index, record) in encoded {
                let byte_len = u32::try_from(record.len()).expect("whale overflow fits in u32");
                self.overflow_entries.push(OverflowEntry {
                    offset: self.write_pos,
                    addr_index,
                    byte_len,
                });
                self.write_pos += u64::from(byte_len);
                write_buf.extend_from_slice(&record);
                if write_buf.len() >= 4 * 1024 * 1024 {
                    self.file.write_all(&write_buf)?;
                    write_buf.clear();
                }
            }
        }

        if !write_buf.is_empty() {
            self.file.write_all(&write_buf)?;
        }
        Ok(())
    }

    pub(crate) fn finish(mut self) -> Result<DenseA2t> {
        debug_assert!(
            Exit::is_locked(),
            "a2t_frozen published outside the exit lock"
        );
        debug_assert_eq!(self.block_spans.len(), self.num_blocks as usize);

        let table_offset = self.write_pos;
        let mut tbl_buf = Vec::with_capacity(1024 * 1024);
        for &(off, len) in &self.block_spans {
            tbl_buf.extend_from_slice(&off.to_le_bytes());
            tbl_buf.extend_from_slice(&len.to_le_bytes());
            if tbl_buf.len() >= 1024 * 1024 {
                self.file.write_all(&tbl_buf)?;
                tbl_buf.clear();
            }
        }
        if !tbl_buf.is_empty() {
            self.file.write_all(&tbl_buf)?;
            tbl_buf.clear();
        }

        let overflow_dir_offset =
            table_offset + (self.block_spans.len() as u64) * BLOCK_SPAN_BYTES;
        for entry in &self.overflow_entries {
            tbl_buf.extend_from_slice(&entry.addr_index.to_le_bytes());
            tbl_buf.extend_from_slice(&entry.offset.to_le_bytes());
            tbl_buf.extend_from_slice(&entry.byte_len.to_le_bytes());
            if tbl_buf.len() >= 1024 * 1024 {
                self.file.write_all(&tbl_buf)?;
                tbl_buf.clear();
            }
        }
        if !tbl_buf.is_empty() {
            self.file.write_all(&tbl_buf)?;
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

        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&hdr)?;
        self.file.flush()?;
        fs::rename(&self.tmp_path, &self.final_path)?;
        self.finished = true;
        // Open without F_NOCACHE so serving reads populate the OS page cache.
        let file = File::open(&self.final_path)?;
        DenseA2t::from_file(file)
    }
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

fn encode_block(
    block_base_addr: u32,
    block_len: usize,
    entries: &[u64],
    frozen_end: u32,
    out: &mut Vec<u8>,
) {
    out.clear();
    let mut counts = [0u8; BLOCK_ADDRS];
    let mut slot_ranges = [(0usize, 0usize); BLOCK_ADDRS];

    let mut idx = 0usize;
    while idx < entries.len() {
        let addr = (entries[idx] >> 32) as u32;
        let slot = (addr - block_base_addr) as usize;
        let start = idx;
        while idx < entries.len() && (entries[idx] >> 32) as u32 == addr {
            idx += 1;
        }
        let group = &entries[start..idx];
        let split = group.partition_point(|&v| (v as u32) < frozen_end);
        if split == 0 {
            counts[slot] = 0;
        } else if split > MAX_INLINE_TXS {
            counts[slot] = OVERFLOW_MARKER;
        } else {
            counts[slot] = split as u8;
            slot_ranges[slot] = (start, start + split);
        }
    }

    // 1. Counts array (`block_len` bytes).
    out.extend_from_slice(&counts[..block_len]);

    // 2. Base `t_0` of the first inline slot.
    let mut base_tx = 0u32;
    for (&c, &(s, _)) in counts[..block_len].iter().zip(&slot_ranges[..block_len]) {
        if (1..=MAX_INLINE_TXS as u8).contains(&c) {
            base_tx = entries[s] as u32;
            break;
        }
    }
    out.extend_from_slice(&base_tx.to_le_bytes());

    // 3. First-tx zigzag deltas across inline slots after the first.
    let mut first_inline = true;
    let mut prev_t0 = base_tx;
    for (&c, &(s, _)) in counts[..block_len].iter().zip(&slot_ranges[..block_len]) {
        if (1..=MAX_INLINE_TXS as u8).contains(&c) {
            let t0 = entries[s] as u32;
            if first_inline {
                first_inline = false;
            } else {
                let delta = i64::from(t0) - i64::from(prev_t0);
                put_svarint(delta, out);
            }
            prev_t0 = t0;
        }
    }

    // 4. Subsequent per-address tx deltas for inline slots with `count >= 2`.
    for (&c, &(s, e)) in counts[..block_len].iter().zip(&slot_ranges[..block_len]) {
        if (2..=MAX_INLINE_TXS as u8).contains(&c) {
            let mut prev = entries[s] as u32;
            for &v in &entries[s + 1..e] {
                let tx = v as u32;
                debug_assert!(tx > prev);
                put_uvarint(u64::from(tx - prev), out);
                prev = tx;
            }
        }
    }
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

fn encode_whale_overflow(entries: &[u64], raw_chunk: &mut Vec<u8>) -> Vec<u8> {
    debug_assert!(entries.len() > MAX_INLINE_TXS);
    let num_chunks = entries.len().div_ceil(OVERFLOW_CHUNK_TXS);
    let mut first_txs = Vec::with_capacity(num_chunks);
    let mut compressed_chunks = Vec::with_capacity(num_chunks);
    let mut total_payload = 0usize;

    for chunk in entries.chunks(OVERFLOW_CHUNK_TXS) {
        let first = chunk[0] as u32;
        first_txs.push(first);
        raw_chunk.clear();
        raw_chunk.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        let mut prev = first;
        for &v in &chunk[1..] {
            let tx = v as u32;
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
