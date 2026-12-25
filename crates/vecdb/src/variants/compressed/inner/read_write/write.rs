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

/// The most a column holds. A block adds a row of 1 to 16 bytes; a midnight adds the most, the blocks
/// of its last 90 minutes to the rows kept around midnights: about 10, and under 64 of 8 bytes.
const HELD_BYTES: usize = 512;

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

    /// Rows on disk, and those held to follow them.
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

    /// Holds the pushed values in memory (see [`AnyStoredVec::hold`]) if they are few and the last
    /// page has room for them.
    pub(super) fn hold_pushed(&mut self) -> Result<bool> {
        let taken = mem::take(self.base.mut_pushed());
        let held = self.hold_rows(&taken, HELD_BYTES)?;
        if held {
            self.base.recycle_pushed(taken);
        } else {
            *self.base.mut_pushed() = taken;
        }
        Ok(held)
    }

    /// Stores `rows` in memory, after the last page's own, unless that fills the page, more than
    /// `max` bytes would wait or a truncation is pending. Returns whether it did. (Columns of
    /// one row size fill a page at the same block, those of 8 bytes at one in 1,024, about once a
    /// week: that block waits for their disk pages, as every block did.)
    fn hold_rows(&mut self, rows: &[T], max: usize) -> Result<bool> {
        let stored_len = self.stored_len();
        {
            let pages = self.pages.read();
            let held = pages.held().len() + size_of_val(rows);
            let has_room = pages
                .last_raw_bytes()
                .is_some_and(|page| page as usize + held < Self::PER_PAGE * Self::SIZE_OF_T);
            if !has_room
                || held > max
                || stored_len != pages.stored_len(Self::PER_PAGE, Self::SIZE_OF_T)
            {
                return Ok(false);
            }
        }
        if rows.is_empty() {
            return Ok(true);
        }
        self.with_cache_update(stored_len, |this| {
            let mut pages = this.pages.write();
            pages.hold(&S::values_bytes(rows));
            this.base.stored_len.set(stored_len + rows.len());
            drop(pages);
            if let Some(cache) = C::cache(&this.cache) {
                cache.extend_tail(stored_len, rows);
            }
            Ok(true)
        })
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

    fn write_slice_inner(
        &mut self,
        incoming: &[T],
        compress: fn(&mut S::Encoder, &[T], usize) -> Result<EncodedChunk>,
    ) -> Result<bool> {
        // Rows the last page has room for go after it, without reading it back. Rows already held
        // go to disk before anything else.
        let appended = !incoming.is_empty() && self.hold_rows(incoming, usize::MAX)?;
        let wrote_held = self.write_held_rows()?;
        if appended {
            self.base.write_header_if_needed()?;
            return Ok(true);
        }

        let stored_len = self.stored_len();
        let incoming_len = incoming.len();

        let (truncate_at, starting_page_index) = {
            let pages = Pages::read(&self.pages);

            let real_stored_len = pages.stored_len(Self::PER_PAGE, Self::SIZE_OF_T);
            if stored_len > real_stored_len {
                return Err(Error::CorruptedRegion {
                    name: self.name().to_string(),
                    region_len: real_stored_len,
                });
            }

            if incoming_len == 0 && stored_len == real_stored_len {
                drop(pages);
                return Ok(self.base.write_header_if_needed()? || wrote_held);
            }

            let starting_page_index = stored_len / Self::PER_PAGE;
            if starting_page_index > pages.len() {
                return Err(Error::CorruptedRegion {
                    name: self.name().to_string(),
                    region_len: pages.len(),
                });
            }

            if starting_page_index < pages.len() {
                let page = pages.get(starting_page_index).ok_or(Error::MissingPage)?;
                let rewrite_page_index = page.chunk_start_page;
                let rewrite_page = pages.get(rewrite_page_index).ok_or(Error::MissingPage)?;
                (rewrite_page.header_start, rewrite_page_index)
            } else {
                (pages.next_start(), starting_page_index)
            }
        };
        // Release the pages lock before accessing the data region.

        // Rebuild only the bounded chunk that contains the truncation point.
        let rewrite_from = starting_page_index * Self::PER_PAGE;
        // Full pages compress; the last partial page is stored raw (avoids recompression on
        // every write).
        let (buf, page_layouts) = if rewrite_from < stored_len {
            let mut values = self.collect_stored_range(rewrite_from, stored_len)?;
            values.extend_from_slice(incoming);
            self.encode_pages_with(&values, starting_page_index, compress)?
        } else {
            self.encode_pages_with(incoming, starting_page_index, compress)?
        };

        self.with_cache_update(stored_len, |this| {
            this.publish(
                truncate_at as usize,
                &buf,
                stored_len + incoming_len,
                |pages| {
                    pages.truncate(starting_page_index);
                    for &(header_bytes, body_bytes, is_raw) in &page_layouts {
                        if is_raw {
                            pages.push_raw(body_bytes)?;
                        } else {
                            pages.push_compressed(header_bytes, body_bytes)?;
                        }
                    }
                    Ok(())
                },
            )?;

            if let Some(cache) = C::cache(&this.cache) {
                cache.extend_tail(stored_len, incoming);
            }

            Ok(true)
        })
    }
}
