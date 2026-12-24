use std::{mem, ops::Range};

use rayon::prelude::*;

use super::{
    super::{CompressionStrategy, PAGES_PER_BLOCK, Pages},
    ReadWriteCompressedVec,
};
use crate::{
    AnyStoredVec, AnyVec, EncodedChunk, Error, Result, VecIndex, VecValue, WritableVec,
    cache::CachePolicy,
};

/// Whether a small write may stay in its column's tail. This release only moves tails to their
/// pages, each as its column opens, so that going back to it from the next one, which writes them,
/// finds every row: an older release finds columns short and starts from the first block. The next
/// one turns this on.
const TAILS: bool = cfg!(test);

impl<I, T, S, C: CachePolicy> ReadWriteCompressedVec<I, T, S, C>
where
    I: VecIndex,
    T: VecValue,
    S: CompressionStrategy<T>,
{
    fn encode_pages_with(
        &self,
        values: &[T],
        starting_page_index: usize,
        compress: fn(&mut S::Encoder, &[T], usize) -> Result<EncodedChunk>,
    ) -> Result<(Vec<u8>, Vec<(Option<u32>, u32, bool)>)> {
        let full_pages = values.len() / Self::PER_PAGE;
        let mut page_offset = 0;
        let mut ranges = Vec::<Range<usize>>::new();
        while page_offset < full_pages {
            let page_index = starting_page_index + page_offset;
            let block_remaining = PAGES_PER_BLOCK - page_index % PAGES_PER_BLOCK;
            let chunk_pages = Self::PAGES_PER_CHUNK
                .min(block_remaining)
                .min(full_pages - page_offset);
            let from = page_offset * Self::PER_PAGE;
            let to = (page_offset + chunk_pages) * Self::PER_PAGE;
            ranges.push(from..to);
            page_offset += chunk_pages;
        }

        let chunks = ranges
            .par_iter()
            .map_init(S::Encoder::default, |encoder, range| {
                compress(encoder, &values[range.clone()], Self::PER_PAGE)
            })
            .collect::<Result<Vec<_>>>()?;
        let mut bytes = Vec::new();
        let mut layouts = Vec::with_capacity(values.len().div_ceil(Self::PER_PAGE));
        for (chunk, range) in chunks.into_iter().zip(ranges) {
            let expected_pages = range.len() / Self::PER_PAGE;
            if chunk.page_count() != expected_pages {
                return Err(Error::InvalidArgument(
                    "compression strategy returned the wrong page count",
                ));
            }
            let (chunk_bytes, header_len, page_ends) = chunk.into_parts();
            let mut previous_end = header_len;
            // `EncodedChunk` ends rise strictly past the header.
            for (index, end) in page_ends.into_iter().enumerate() {
                let body_bytes = end - previous_end;
                layouts.push(((index == 0).then_some(header_len), body_bytes, false));
                previous_end = end;
            }
            bytes.extend(chunk_bytes);
        }

        let raw_from = full_pages * Self::PER_PAGE;
        if raw_from < values.len() {
            // Less than a page: under `COMPRESSED_PAGE_SIZE` bytes.
            let raw = S::values_bytes(&values[raw_from..]);
            bytes.extend_from_slice(&raw);
            layouts.push((Some(0), raw.len() as u32, true));
        }

        Ok((bytes, layouts))
    }

    /// Rows on disk.
    #[inline]
    pub(super) fn written_len(&self) -> usize {
        self.pages
            .read()
            .stored_len(Self::PER_PAGE, Self::SIZE_OF_T)
    }

    /// Reads back and encodes outside the cache gate, so readers wait only for publication.
    pub(super) fn write_pushed(&mut self) -> Result<bool> {
        let taken = mem::take(self.base.mut_pushed());
        let result = self.write_slice_inner(&taken, S::compress_chunk);
        self.base.recycle_pushed(taken);
        result
    }

    /// Encodes and appends a slice directly, bypassing the staging `pushed` buffer.
    pub fn write_slice(&mut self, values: &[T]) -> Result<bool> {
        self.write_slice_with(values, S::compress_chunk)
    }

    pub(crate) fn write_slice_with(
        &mut self,
        values: &[T],
        compress: fn(&mut S::Encoder, &[T], usize) -> Result<EncodedChunk>,
    ) -> Result<bool> {
        self.write_direct(|this| this.write_slice_inner(values, compress))
    }

    pub(super) fn write_slice_inner(
        &mut self,
        incoming: &[T],
        compress: fn(&mut S::Encoder, &[T], usize) -> Result<EncodedChunk>,
    ) -> Result<bool> {
        let stored_len = self.stored_len();
        let (paged, written) = {
            let pages = self.pages.read();
            (
                pages.paged_len(Self::PER_PAGE, Self::SIZE_OF_T),
                pages.stored_len(Self::PER_PAGE, Self::SIZE_OF_T),
            )
        };
        if stored_len > written {
            return Err(Error::CorruptedRegion {
                name: self.name().to_string(),
                region_len: written,
            });
        }
        if incoming.is_empty()
            && stored_len == written
            && (paged == written || self.stays_in_tail(paged, written))
        {
            return self.base.write_header_if_needed();
        }
        if stored_len >= paged && self.stays_in_tail(paged, stored_len + incoming.len()) {
            return self.write_tail(stored_len - paged, incoming);
        }
        if stored_len <= paged {
            return self.write_pages(stored_len, incoming, compress);
        }
        let mut rows = self.collect_stored_range(paged, stored_len)?;
        rows.extend_from_slice(incoming);
        self.write_pages(paged, &rows, compress)
    }

    /// Whether the rows from `paged`, the pages' count, up to `len` stay in the tail: they do until
    /// the count crosses a multiple of what a tail holds. So they always fit, a column writes its
    /// pages once per that many rows, and a large write at once. Each column's multiples are
    /// shifted by its region's number (a series has four regions), so one block moves a few
    /// columns' rows, not all.
    fn stays_in_tail(&self, paged: usize, len: usize) -> bool {
        let shift = self.region().index() / 4;
        TAILS && (paged + shift) / Self::TAIL_ROWS == (len + shift) / Self::TAIL_ROWS
    }

    /// Keeps the tail's first `kept` rows and writes `incoming` after them, leaving the pages,
    /// their table and both regions' metadata alone.
    fn write_tail(&mut self, kept: usize, incoming: &[T]) -> Result<bool> {
        let stored_len = self.stored_len();
        self.with_cache_update(stored_len, |this| {
            let mut pages = this.pages.write();
            this.base.region.write_tail(
                (stored_len - kept) as u64,
                kept * Self::SIZE_OF_T,
                &S::values_bytes(incoming),
            );
            pages.tail_rows = kept + incoming.len();
            this.base.stored_len.set(stored_len + incoming.len());
            drop(pages);
            this.base.write_header_if_needed()?;
            if let Some(cache) = C::cache(&this.cache) {
                cache.extend_tail(stored_len, incoming);
            }
            Ok(true)
        })
    }

    /// Cuts the pages to `from` rows and writes `rows` after them: the tail's first, if it has any.
    fn write_pages(
        &mut self,
        from: usize,
        rows: &[T],
        compress: fn(&mut S::Encoder, &[T], usize) -> Result<EncodedChunk>,
    ) -> Result<bool> {
        let (truncate_at, starting_page_index, partial_page) = {
            let pages = Pages::read(&self.pages);

            let starting_page_index = from / Self::PER_PAGE;
            if starting_page_index > pages.len() {
                return Err(Error::CorruptedRegion {
                    name: self.name().to_string(),
                    region_len: pages.len(),
                });
            }

            if starting_page_index < pages.len() {
                let partial_len = from % Self::PER_PAGE;
                let page = pages.get(starting_page_index).ok_or(Error::MissingPage)?;
                let rewrite_page_index = page.chunk_start_page;
                let rewrite_page = pages.get(rewrite_page_index).ok_or(Error::MissingPage)?;
                (
                    rewrite_page.header_start,
                    rewrite_page_index,
                    if partial_len != 0 {
                        Some((page, partial_len, starting_page_index))
                    } else {
                        None
                    },
                )
            } else {
                (pages.next_start(), starting_page_index, None)
            }
        };
        // Release the pages lock before accessing the data region.

        // Fast path: append to existing raw page without reading it back.
        if let Some((page, partial_len, page_index)) = partial_page
            && page.raw
            && starting_page_index == page_index
            && partial_len == page.values_count(Self::PER_PAGE, Self::SIZE_OF_T)
            && partial_len + rows.len() < Self::PER_PAGE
        {
            let raw = S::values_bytes(rows);
            let append_at = page.end() as usize;
            // The grown page stays under a page: under `COMPRESSED_PAGE_SIZE` bytes.
            let total_bytes = page.bytes + raw.len() as u32;
            return self.publish_cached(append_at, &raw, from, rows, |pages| {
                pages.grow_last_raw(total_bytes)
            });
        }

        // Rebuild only the bounded chunk that contains the truncation point.
        let rewrite_from = starting_page_index * Self::PER_PAGE;
        // Full pages compress; the last partial page is stored raw (avoids recompression on
        // every write).
        let (buf, page_layouts) = if rewrite_from < from {
            let mut values = self.collect_stored_range(rewrite_from, from)?;
            values.extend_from_slice(rows);
            self.encode_pages_with(&values, starting_page_index, compress)?
        } else {
            self.encode_pages_with(rows, starting_page_index, compress)?
        };

        self.publish_cached(truncate_at as usize, &buf, from, rows, |pages| {
            pages.truncate(starting_page_index);
            for &(header_bytes, body_bytes, is_raw) in &page_layouts {
                if is_raw {
                    pages.push_raw(body_bytes)?;
                } else {
                    pages.push_compressed(header_bytes, body_bytes)?;
                }
            }
            Ok(())
        })
    }

    /// [`Self::publish`]es pages that hold `rows` from row `from` on, and gives the cache those it
    /// hasn't seen: the first ones may have been the tail's.
    fn publish_cached(
        &mut self,
        at: usize,
        bytes: &[u8],
        from: usize,
        rows: &[T],
        update_pages: impl FnOnce(&mut Pages) -> Result<()>,
    ) -> Result<bool> {
        let stored_len = self.stored_len();
        self.with_cache_update(stored_len, |this| {
            this.publish(at, bytes, from + rows.len(), update_pages)?;
            if let Some(cache) = C::cache(&this.cache) {
                cache.extend_tail(stored_len, &rows[stored_len - from..]);
            }
            Ok(true)
        })
    }
}
