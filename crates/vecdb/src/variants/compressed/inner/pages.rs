use std::hint::black_box;

use parking_lot::{RwLock, RwLockReadGuard};
use rawdb::{Database, Reader, Region};

use super::Page;
use crate::{Error, HEADER_OFFSET, Result, base::clear_pushed};

pub const PAGES_PER_BLOCK: usize = 16;
const BLOCK_BASE_BYTES: usize = size_of::<u64>();
const RECORD_BYTES: usize = size_of::<u32>() * 2;
const BLOCK_BYTES: usize = BLOCK_BASE_BYTES + PAGES_PER_BLOCK * RECORD_BYTES;
/// Promote already-populated `_pages` regions of at least 10 MiB into compact 4-byte-per-record
/// heap blocks on `import()`, covering all large hot serving tables while keeping smaller tables
/// (and freshly created sync tables) mapped in `region` with zero heap overhead.
/// Under `cfg(test)`, drop the threshold to 4 blocks so the model tests cover both forms.
#[cfg(not(test))]
const INLINE_MIN_BYTES: usize = 10 << 20;
#[cfg(test)]
const INLINE_MIN_BYTES: usize = 4 * BLOCK_BYTES;

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(*bytes[offset..].first_chunk::<8>().unwrap())
}

fn read_record(bytes: &[u8], offset: usize) -> PageRecord {
    PageRecord {
        span: u32::from_le_bytes(*bytes[offset..].first_chunk::<4>().unwrap()),
        body_and_flags: u32::from_le_bytes(*bytes[offset + 4..].first_chunk::<4>().unwrap()),
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct PageRecord {
    span: u32,
    body_and_flags: u32,
}

impl PageRecord {
    const RAW_FLAG: u32 = 1 << 31;
    const CHUNK_START_FLAG: u32 = 1 << 30;
    const BODY_MASK: u32 = Self::CHUNK_START_FLAG - 1;

    fn new(span: u32, body: u32, chunk_start: bool, raw: bool) -> Result<Self> {
        debug_assert!(span >= body);
        if body == 0 || body > Self::BODY_MASK {
            return Err(Error::InvalidArgument("invalid compressed page size"));
        }
        let mut body_and_flags = body;
        if chunk_start {
            body_and_flags |= Self::CHUNK_START_FLAG;
        }
        if raw {
            body_and_flags |= Self::RAW_FLAG;
        }
        Ok(Self {
            span,
            body_and_flags,
        })
    }

    fn is_valid(self, local: usize, allow_raw: bool) -> bool {
        self.body() != 0
            && self.span >= self.body()
            && (local != 0 || self.is_chunk_start())
            && (!self.is_raw() || (allow_raw && self.is_chunk_start() && self.span == self.body()))
            && (self.is_chunk_start() || self.span == self.body())
    }

    #[inline]
    fn body(self) -> u32 {
        self.body_and_flags & Self::BODY_MASK
    }

    #[inline]
    fn is_chunk_start(self) -> bool {
        self.body_and_flags & Self::CHUNK_START_FLAG != 0
    }

    #[inline]
    fn is_raw(self) -> bool {
        self.body_and_flags & Self::RAW_FLAG != 0
    }
}

/// 4-byte in-memory record: `bits 0..15` body, `bits 15..30` header_len (`span - body`),
/// `bit 30` chunk_start, `bit 31` raw. Falls back to `Mapped` on `import` if an existing record
/// exceeds 32,767 B.
#[derive(Debug, Clone, Copy, Default)]
#[repr(transparent)]
struct PackedPageRecord(u32);

impl PackedPageRecord {
    const FIELD_MAX: u32 = (1 << 15) - 1;
    const FLAGS_MASK: u32 = PageRecord::CHUNK_START_FLAG | PageRecord::RAW_FLAG;

    fn try_from_record(record: PageRecord) -> Option<Self> {
        let body = record.body();
        let header_len = record.span.checked_sub(body)?;
        (body <= Self::FIELD_MAX && header_len <= Self::FIELD_MAX).then_some(Self(
            body | (header_len << 15) | (record.body_and_flags & Self::FLAGS_MASK),
        ))
    }

    #[inline]
    fn to_record(self) -> PageRecord {
        let (body, header_len) = (self.0 & Self::FIELD_MAX, (self.0 >> 15) & Self::FIELD_MAX);
        PageRecord {
            span: body + header_len,
            body_and_flags: body | (self.0 & Self::FLAGS_MASK),
        }
    }
}

#[derive(Debug, Clone)]
struct Block<R> {
    base: u64,
    records: [R; PAGES_PER_BLOCK],
}

type PageBlock = Block<PageRecord>;
type PackedPageBlock = Block<PackedPageRecord>;

const _: () = assert!(size_of::<PackedPageBlock>() == 72);

impl<R: Copy + Default> Block<R> {
    fn new(base: u64) -> Self {
        Self {
            base,
            records: [R::default(); PAGES_PER_BLOCK],
        }
    }
}

fn decode_block(
    bytes: &[u8],
    offset: usize,
    record_count: usize,
    is_last_block: bool,
    expected_base: Option<u64>,
    pack: bool,
) -> Option<(Option<PackedPageBlock>, u64, Option<u32>)> {
    let base = read_u64(bytes, offset);
    if expected_base.is_some_and(|expected| base != expected) {
        return None;
    }
    let mut packed = pack.then(|| PackedPageBlock::new(base));
    let mut end = base;
    let mut raw_bytes = None;
    for local in 0..record_count {
        let record = read_record(bytes, offset + BLOCK_BASE_BYTES + local * RECORD_BYTES);
        if !record.is_valid(local, is_last_block && local + 1 == record_count) {
            return None;
        }
        if record.is_raw() {
            raw_bytes = Some(record.body());
        }
        end = end.checked_add(record.span as u64)?;
        if let Some(block) = &mut packed
            && let Some(p) = PackedPageRecord::try_from_record(record)
        {
            block.records[local] = p;
        } else {
            packed = None;
        }
    }
    Some((packed, end, raw_bytes))
}

fn validate_blocks(
    bytes: &[u8],
    len: usize,
    block_count: usize,
    pack: bool,
) -> Option<(Option<Vec<PackedPageBlock>>, u64, Option<u32>)> {
    // Room for a 64th more: a full list takes twice its room at the next push, and leaves the old one's behind.
    let mut packed = pack.then(|| Vec::with_capacity(block_count + block_count / 64));
    let mut expected_base = HEADER_OFFSET as u64;
    let mut last_raw_bytes = None;
    for block_index in 0..block_count {
        let record_count = (len - block_index * PAGES_PER_BLOCK).min(PAGES_PER_BLOCK);
        let (block, end, raw_bytes) = decode_block(
            bytes,
            block_index * BLOCK_BYTES,
            record_count,
            block_index + 1 == block_count,
            Some(expected_base),
            packed.is_some(),
        )?;
        expected_base = end;
        last_raw_bytes = raw_bytes;
        if let Some(vec) = &mut packed
            && let Some(p) = block
        {
            vec.push(p);
        } else {
            packed = None;
        }
    }
    Some((packed, expected_base, last_raw_bytes))
}

#[derive(Debug, Clone)]
enum PageBlocks {
    Inline(Vec<PackedPageBlock>),
    Mapped {
        /// Blocks `0..tail_start` live in `region`; blocks `tail_start..` live in `tail`.
        /// At idle (after `import` or `flush`), `tail` is empty and `tail_start == block_count`.
        tail_start: usize,
        tail: Vec<PageBlock>,
    },
}

impl PageBlocks {
    fn mapped(tail_start: usize) -> Self {
        Self::Mapped {
            tail_start,
            tail: Vec::new(),
        }
    }
}

/// Query-pinned view of [`Pages`]: holds the page-table read lock and, when mapped, pins one
/// `rawdb::Reader` for the whole read so lookups take zero per-page locks.
pub(crate) struct PagesReader<'a> {
    // Dropped before `pages` so the `_pages` region read lock releases before the table lock.
    reader: Option<Reader>,
    pages: RwLockReadGuard<'a, Pages>,
}

impl PagesReader<'_> {
    pub(crate) fn len(&self) -> usize {
        self.pages.len()
    }

    pub(crate) fn stored_len(&self, per_page: usize, value_size: usize) -> usize {
        self.pages.stored_len(per_page, value_size)
    }

    pub(crate) fn next_start(&self) -> u64 {
        self.pages.next_start()
    }

    /// See [`Pages::held`].
    pub(crate) fn held(&self) -> &[u8] {
        &self.pages.held
    }

    pub(crate) fn get(&self, page_index: usize) -> Option<Page> {
        self.pages.get_with(self.reader.as_ref(), page_index)
    }

    pub(crate) fn stored_byte_range(
        &self,
        from: usize,
        to: usize,
        values_per_page: usize,
    ) -> Option<(usize, usize)> {
        if from >= to {
            return None;
        }
        let first = self.get(from / values_per_page)?;
        let last = self.get((to - 1) / values_per_page)?;
        let start = first.header_start as usize;
        Some((start, last.end() as usize - start))
    }
}

/// Page metadata, stored apart from the compressed data so reads find a page without scanning.
/// Large imported tables (`>= INLINE_MIN_BYTES`) live inline in packed 72-byte heap blocks;
/// smaller tables stay mapped in `region` while buffering only dirty tail blocks until flush.
#[derive(Debug, Clone)]
pub struct Pages {
    region: Region,
    blocks: PageBlocks,
    len: usize,
    /// Byte end of the last page (or `HEADER_OFFSET` when empty).
    next_start: u64,
    /// Body byte length of the last page when it is raw, else `None`.
    last_raw_bytes: Option<u32>,
    /// Index of the first changed metadata block.
    change_at: Option<usize>,
    /// Whether the last page's record changed in place.
    last_grown: bool,
    /// The bytes of the rows that follow the last page's own, a raw one, and are not on disk yet:
    /// the records say what is. Readers read them as part of that page.
    held: Vec<u8>,
}

impl Pages {
    pub fn import(db: &Database, name: &str, page_capacity: usize) -> Result<Self> {
        let region = db.create_region_if_needed(name)?;
        if page_capacity > 0 {
            let (full, rem) = (
                page_capacity / PAGES_PER_BLOCK,
                page_capacity % PAGES_PER_BLOCK,
            );
            let capacity = full
                .checked_mul(BLOCK_BYTES)
                .and_then(|b| {
                    b.checked_add(if rem == 0 {
                        0
                    } else {
                        BLOCK_BASE_BYTES + rem * RECORD_BYTES
                    })
                })
                .ok_or(Error::Overflow)?;
            region.reserve_capacity(capacity)?;
        }
        let reader = region.create_reader();
        let bytes = reader.read_all();
        let (full_blocks, tail_bytes) = (bytes.len() / BLOCK_BYTES, bytes.len() % BLOCK_BYTES);
        let tail_records = if tail_bytes == 0 {
            0
        } else if tail_bytes < BLOCK_BASE_BYTES + RECORD_BYTES {
            return Err(Error::WrongLength {
                expected: BLOCK_BASE_BYTES + RECORD_BYTES,
                received: tail_bytes,
            });
        } else {
            let records_bytes = tail_bytes - BLOCK_BASE_BYTES;
            if !records_bytes.is_multiple_of(RECORD_BYTES) {
                return Err(Error::WrongLength {
                    expected: RECORD_BYTES,
                    received: records_bytes % RECORD_BYTES,
                });
            }
            records_bytes / RECORD_BYTES
        };
        let len = full_blocks * PAGES_PER_BLOCK + tail_records;
        let block_count = len.div_ceil(PAGES_PER_BLOCK);
        let corrupted = || Error::CorruptedRegion {
            name: name.to_string(),
            region_len: bytes.len(),
        };

        let (blocks, next_start, last_raw_bytes) = if block_count == 0 {
            (PageBlocks::mapped(0), HEADER_OFFSET as u64, None)
        } else if bytes.len() >= INLINE_MIN_BYTES {
            let (packed, next_start, last_raw_bytes) =
                validate_blocks(bytes, len, block_count, true).ok_or_else(corrupted)?;
            let blocks = packed.map_or_else(|| PageBlocks::mapped(block_count), PageBlocks::Inline);
            (blocks, next_start, last_raw_bytes)
        } else {
            if read_u64(bytes, 0) != HEADER_OFFSET as u64 {
                return Err(corrupted());
            }
            let last_block = block_count - 1;
            let last_records = len - last_block * PAGES_PER_BLOCK;
            let (_, next_start, last_raw_bytes) = decode_block(
                bytes,
                last_block * BLOCK_BYTES,
                last_records,
                true,
                None,
                false,
            )
            .ok_or_else(corrupted)?;
            #[cfg(debug_assertions)]
            validate_blocks(bytes, len, block_count, false).ok_or_else(corrupted)?;
            (PageBlocks::mapped(block_count), next_start, last_raw_bytes)
        };

        drop(reader);
        Ok(Self {
            region,
            blocks,
            len,
            next_start,
            last_raw_bytes,
            change_at: None,
            last_grown: false,
            held: Vec::new(),
        })
    }

    pub(crate) fn read(lock: &RwLock<Self>) -> PagesReader<'_> {
        let pages = lock.read_recursive();
        let reader = match pages.blocks {
            PageBlocks::Inline(_) | PageBlocks::Mapped { tail_start: 0, .. } => None,
            PageBlocks::Mapped { .. } => Some(pages.region.create_reader()),
        };
        PagesReader { reader, pages }
    }

    pub(crate) fn last_raw_bytes(&self) -> Option<u32> {
        self.last_raw_bytes
    }

    fn read_block(reader: &Reader, block_index: usize, record_count: usize) -> PageBlock {
        let bytes = reader.read(
            block_index * BLOCK_BYTES,
            BLOCK_BASE_BYTES + record_count * RECORD_BYTES,
        );
        let mut block = PageBlock::new(read_u64(bytes, 0));
        for (local, slot) in block.records[..record_count].iter_mut().enumerate() {
            *slot = read_record(bytes, BLOCK_BASE_BYTES + local * RECORD_BYTES);
        }
        block
    }

    fn tail_block_mut<'a>(
        region: &Region,
        tail_start: &mut usize,
        tail: &'a mut Vec<PageBlock>,
        block_index: usize,
        existing_records: usize,
    ) -> &'a mut PageBlock {
        if block_index < *tail_start {
            debug_assert!(tail.is_empty() && block_index + 1 == *tail_start);
            let reader = region.create_reader();
            tail.push(Self::read_block(&reader, block_index, existing_records));
            *tail_start = block_index;
        }
        &mut tail[block_index - *tail_start]
    }

    pub fn flush(&mut self) -> Result<()> {
        let block_count = self.len.div_ceil(PAGES_PER_BLOCK);
        if let Some(change_at) = self.change_at {
            let mut bytes = Vec::with_capacity(block_count.saturating_sub(change_at) * BLOCK_BYTES);
            for block_index in change_at..block_count {
                let count = (self.len - block_index * PAGES_PER_BLOCK).min(PAGES_PER_BLOCK);
                let (base, records) = match &self.blocks {
                    PageBlocks::Inline(blocks) => (
                        blocks[block_index].base,
                        blocks[block_index].records.map(PackedPageRecord::to_record),
                    ),
                    PageBlocks::Mapped { tail_start, tail } => {
                        let block = &tail[block_index - *tail_start];
                        (block.base, block.records)
                    }
                };
                bytes.extend_from_slice(&base.to_le_bytes());
                for record in &records[..count] {
                    bytes.extend_from_slice(&record.span.to_le_bytes());
                    bytes.extend_from_slice(&record.body_and_flags.to_le_bytes());
                }
            }
            self.region
                .truncate_write(change_at * BLOCK_BYTES, &bytes)?;
            self.change_at = None;
        } else if self.last_grown {
            // The last record ends the region: rewrite just its eight bytes.
            let page_index = self.len - 1;
            let (block, local) = (page_index / PAGES_PER_BLOCK, page_index % PAGES_PER_BLOCK);
            let record = match &self.blocks {
                PageBlocks::Inline(blocks) => blocks[block].records[local].to_record(),
                PageBlocks::Mapped { tail_start, tail } => tail[block - *tail_start].records[local],
            };
            let mut bytes = [0; RECORD_BYTES];
            bytes[..4].copy_from_slice(&record.span.to_le_bytes());
            bytes[4..].copy_from_slice(&record.body_and_flags.to_le_bytes());
            let at = block * BLOCK_BYTES + BLOCK_BASE_BYTES + local * RECORD_BYTES;
            self.region.write_at(&bytes, at)?;
        } else {
            return Ok(());
        }
        self.last_grown = false;
        if let PageBlocks::Mapped { tail_start, tail } = &mut self.blocks {
            *tail = Vec::new();
            *tail_start = block_count;
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn get(&self, page_index: usize) -> Option<Page> {
        self.get_with(None, page_index)
    }

    fn get_with(&self, reader: Option<&Reader>, page_index: usize) -> Option<Page> {
        if page_index >= self.len {
            return None;
        }
        let (block_index, local_index) =
            (page_index / PAGES_PER_BLOCK, page_index % PAGES_PER_BLOCK);
        match &self.blocks {
            PageBlocks::Inline(blocks) => {
                let block = &blocks[block_index];
                Self::resolve_page(block.base, block_index, local_index, |i| {
                    block.records[i].to_record()
                })
            }
            PageBlocks::Mapped { tail_start, tail } => {
                if let Some(tail_index) = block_index.checked_sub(*tail_start) {
                    let block = &tail[tail_index];
                    Self::resolve_page(block.base, block_index, local_index, |i| block.records[i])
                } else {
                    let owned;
                    let reader = if let Some(reader) = reader {
                        reader
                    } else {
                        owned = self.region.create_reader();
                        &owned
                    };
                    let bytes = reader.read(
                        block_index * BLOCK_BYTES,
                        BLOCK_BASE_BYTES + (local_index + 1) * RECORD_BYTES,
                    );
                    Self::resolve_page(read_u64(bytes, 0), block_index, local_index, |i| {
                        read_record(bytes, BLOCK_BASE_BYTES + i * RECORD_BYTES)
                    })
                }
            }
        }
    }

    fn resolve_page(
        base: u64,
        block_index: usize,
        local_index: usize,
        mut record_at: impl FnMut(usize) -> PageRecord,
    ) -> Option<Page> {
        let (mut end, mut header_start, mut header_end) = (base, base, base);
        let mut chunk_start_page = block_index * PAGES_PER_BLOCK;
        for local in 0..=local_index {
            let record = record_at(local);
            let previous_end = end;
            end = end.checked_add(record.span as u64)?;
            let start = end - record.body() as u64;
            if record.is_chunk_start() {
                header_start = previous_end;
                header_end = start;
                chunk_start_page = block_index * PAGES_PER_BLOCK + local;
            }
            if local == local_index {
                return Some(Page {
                    header_start,
                    header_end,
                    start,
                    bytes: record.body(),
                    chunk_start_page,
                    raw: record.is_raw(),
                });
            }
        }
        None
    }

    pub fn last(&self) -> Option<Page> {
        self.len.checked_sub(1).and_then(|index| self.get(index))
    }

    pub fn push_compressed(&mut self, header_bytes: Option<u32>, body_bytes: u32) -> Result<()> {
        self.push(header_bytes, body_bytes, false)
    }

    pub fn push_raw(&mut self, body_bytes: u32) -> Result<()> {
        self.push(Some(0), body_bytes, true)
    }

    fn push(&mut self, header_bytes: Option<u32>, body_bytes: u32, raw: bool) -> Result<()> {
        let (block_index, local_index) = (self.len / PAGES_PER_BLOCK, self.len % PAGES_PER_BLOCK);
        if local_index == 0 && header_bytes.is_none() {
            return Err(Error::InvalidArgument(
                "compression chunks cannot cross page-table blocks",
            ));
        }
        let span = header_bytes
            .unwrap_or_default()
            .checked_add(body_bytes)
            .ok_or(Error::Overflow)?;
        let record = PageRecord::new(span, body_bytes, header_bytes.is_some(), raw)?;
        let next_start = self
            .next_start
            .checked_add(span as u64)
            .ok_or(Error::Overflow)?;
        let packed = match &self.blocks {
            PageBlocks::Inline(_) => Some(PackedPageRecord::try_from_record(record).ok_or(
                Error::InvalidArgument(
                    "compressed page header or body exceeds 32,767-byte inline packed limit",
                ),
            )?),
            PageBlocks::Mapped { .. } => None,
        };

        if self.last_grown && self.len > 0 {
            self.set_changed_at((self.len - 1) / PAGES_PER_BLOCK);
            self.last_grown = false;
        }
        match &mut self.blocks {
            PageBlocks::Inline(blocks) => {
                if local_index == 0 {
                    blocks.push(PackedPageBlock::new(self.next_start));
                }
                blocks[block_index].records[local_index] = packed.unwrap();
            }
            PageBlocks::Mapped { tail_start, tail } => {
                let block = if local_index == 0 {
                    debug_assert_eq!(block_index, *tail_start + tail.len());
                    tail.push(PageBlock::new(self.next_start));
                    tail.last_mut().unwrap()
                } else {
                    Self::tail_block_mut(&self.region, tail_start, tail, block_index, local_index)
                };
                block.records[local_index] = record;
            }
        }

        self.len += 1;
        self.next_start = next_start;
        self.last_raw_bytes = raw.then_some(body_bytes);
        self.set_changed_at(block_index);
        Ok(())
    }

    pub(crate) fn held(&self) -> &[u8] {
        &self.held
    }

    /// Adds rows after the last page's own, a raw one with room for them.
    pub(crate) fn hold(&mut self, rows: &[u8]) {
        debug_assert!(self.last_raw_bytes.is_some());
        self.held.extend_from_slice(rows);
    }

    /// Brings the last block, which ends the table's region, in from disk: [`Self::place_held`] may
    /// read all of it, and [`Self::flush`] writes over its last record. It spans two disk pages at
    /// most.
    pub(crate) fn load_last_block(&self) {
        let reader = self.region.create_reader();
        let block = reader.read_from((self.len - 1) / PAGES_PER_BLOCK * BLOCK_BYTES);
        black_box((block.first().copied(), block.last().copied()));
    }

    /// Grows the last page by the held rows, once they are in its region.
    pub(crate) fn place_held(&mut self) -> Result<()> {
        let page_index = self.len - 1;
        let (block_index, local_index) =
            (page_index / PAGES_PER_BLOCK, page_index % PAGES_PER_BLOCK);
        let old_body = self
            .last_raw_bytes
            .expect("held rows follow a raw last page");
        // The grown page stays under a page: under `COMPRESSED_PAGE_SIZE` bytes.
        let body_bytes = old_body + self.held.len() as u32;
        let new_record = PageRecord::new(body_bytes, body_bytes, true, true)?;
        let packed = match &self.blocks {
            PageBlocks::Inline(_) => Some(PackedPageRecord::try_from_record(new_record).ok_or(
                Error::InvalidArgument("raw page body exceeds 32,767-byte inline packed limit"),
            )?),
            PageBlocks::Mapped { .. } => None,
        };
        match &mut self.blocks {
            PageBlocks::Inline(blocks) => {
                let slot = &mut blocks[block_index].records[local_index];
                debug_assert!(slot.to_record().is_raw() && slot.to_record().body() == old_body);
                *slot = packed.unwrap();
            }
            PageBlocks::Mapped { tail_start, tail } => {
                let block = Self::tail_block_mut(
                    &self.region,
                    tail_start,
                    tail,
                    block_index,
                    local_index + 1,
                );
                let slot = &mut block.records[local_index];
                debug_assert!(slot.is_raw() && slot.body() == old_body);
                *slot = new_record;
            }
        }
        self.next_start += self.held.len() as u64;
        self.last_raw_bytes = Some(body_bytes);
        self.last_grown = true;
        clear_pushed(&mut self.held);
        Ok(())
    }

    fn set_changed_at(&mut self, block_index: usize) {
        if self.change_at.is_none_or(|index| index > block_index) {
            self.change_at.replace(block_index);
        }
    }

    pub fn truncate(&mut self, page_index: usize) -> Option<Page> {
        debug_assert!(self.held.is_empty(), "held rows are written before a rewrite");
        let page = self.get(page_index);
        if page_index >= self.len {
            return page;
        }
        self.len = page_index;
        let (new_blocks, new_local) = (
            page_index.div_ceil(PAGES_PER_BLOCK),
            page_index % PAGES_PER_BLOCK,
        );
        match &mut self.blocks {
            PageBlocks::Inline(blocks) => blocks.truncate(new_blocks),
            PageBlocks::Mapped { tail_start, tail } => {
                if new_blocks > *tail_start {
                    tail.truncate(new_blocks - *tail_start);
                } else if new_local == 0 {
                    tail.clear();
                    *tail_start = new_blocks;
                } else {
                    let target = new_blocks - 1;
                    let reader = self.region.create_reader();
                    let block = Self::read_block(&reader, target, new_local);
                    tail.clear();
                    tail.push(block);
                    *tail_start = target;
                }
            }
        }
        self.last_grown = false;
        let last = self.last();
        self.next_start = last.map_or(HEADER_OFFSET as u64, |p| p.end());
        self.last_raw_bytes = last.and_then(|p| p.raw.then_some(p.bytes));
        self.set_changed_at(page_index / PAGES_PER_BLOCK);
        page
    }

    pub fn next_start(&self) -> u64 {
        self.next_start
    }

    pub fn stored_len(&self, per_page: usize, value_size: usize) -> usize {
        if self.len == 0 {
            return 0;
        }
        let last_values = match self.last_raw_bytes {
            Some(bytes) => (bytes as usize + self.held.len()) / value_size,
            None => per_page,
        };
        (self.len - 1) * per_page + last_values
    }

    pub fn remove(self) -> Result<()> {
        self.region.remove()?;
        Ok(())
    }
}
