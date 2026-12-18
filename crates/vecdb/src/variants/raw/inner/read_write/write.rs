use std::mem;

use super::{super::RawStrategy, ReadWriteRawVec};
use crate::{
    AnyStoredVec, AnyVec, Error, HEADER_OFFSET, Result, VecIndex, VecValue, cache::CachePolicy,
};

impl<I, T, S, C: CachePolicy> ReadWriteRawVec<I, T, S, C>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    /// Rows on disk.
    #[inline]
    pub(super) fn written_len(&self) -> usize {
        (self.region().meta().byte_len() - HEADER_OFFSET) / Self::SIZE_OF_T
    }

    /// Reserves region capacity for at least `len` total rows, avoiding repeated region
    /// reallocations and data copies during bulk appends.
    pub fn reserve_capacity(&self, len: usize) -> Result<()> {
        let bytes = len
            .checked_mul(Self::SIZE_OF_T)
            .and_then(|bytes| bytes.checked_add(HEADER_OFFSET))
            .ok_or(Error::Overflow)?;
        self.region().reserve_capacity(bytes)?;
        Ok(())
    }

    /// Appends `values` directly without staging them through the `pushed` buffer.
    pub fn write_slice(&mut self, values: &[T]) -> Result<bool> {
        let flushed = if !self.base.pushed().is_empty() {
            self.write()?
        } else {
            false
        };
        let guard = self.header().begin_write()?;
        let result = self.write_slice_inner(values);
        if result.is_ok() {
            self.base.unwritten_baseline = false;
        }
        guard.finish(result.map(|wrote| flushed || wrote))
    }

    /// Appends the pushed values after the stored length, cutting a pending truncation.
    pub(super) fn write_pushed(&mut self) -> Result<bool> {
        let taken = mem::take(self.base.mut_pushed());
        let result = self.write_slice_inner(&taken);
        self.base.recycle_pushed(taken);
        result
    }

    fn write_slice_inner(&mut self, incoming: &[T]) -> Result<bool> {
        self.with_cache_update(self.stored_len(), |this| {
            let stored_len = this.stored_len();
            let incoming_len = incoming.len();
            let real_stored_len = this.real_stored_len();
            let truncated = stored_len < real_stored_len;
            let has_new_data = incoming_len != 0;

            if stored_len > real_stored_len {
                return Err(Error::CorruptedRegion {
                    name: this.name().to_string(),
                    region_len: real_stored_len,
                });
            }

            if !truncated && !has_new_data {
                return this.base.write_header_if_needed();
            }

            let from = stored_len * Self::SIZE_OF_T + HEADER_OFFSET;

            if has_new_data {
                this.region()
                    .truncate_write(from, &S::values_bytes(incoming))?;
                this.base.write_header_if_needed()?;
                this.base.stored_len.set(stored_len + incoming_len);
                if let Some(cache) = C::cache(&this.cache) {
                    cache.extend_tail(stored_len, incoming);
                }
            } else {
                this.region().truncate(from)?;
                this.base.write_header_if_needed()?;
            }
            Ok(true)
        })
    }
}
