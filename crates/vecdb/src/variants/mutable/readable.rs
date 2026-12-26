use crate::{
    AnyStoredVec, AnyVec, RawStrategy, ReadWriteRawVec, ReadableVec, VecIndex, VecValue,
    WritableVec, unlikely,
};

use super::MutableVec;

impl<I, T, S> MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    #[inline]
    fn has_mutations(&self) -> bool {
        !self.holes().is_empty() || !self.updated.current.is_empty()
    }

    fn read_mutated_into(&self, from: usize, to: usize, buf: &mut Vec<T>) {
        let stored_len = self.vec.stored_len();
        let stored_to = to.min(stored_len);
        let reader = self.vec.reader();
        let mut holes = self.holes().range(from..to).peekable();
        let mut updated = self
            .updated
            .current
            .range(from.min(stored_to)..stored_to)
            .peekable();

        for index in from..stored_to {
            if unlikely(holes.peek() == Some(&&index)) {
                holes.next();
                // A rollback restores a hole's backing value as an update: skip it too.
                if updated.peek().is_some_and(|&(&key, _)| key == index) {
                    updated.next();
                }
                continue;
            }
            buf.push(if unlikely(updated.peek().is_some_and(|&(&key, _)| key == index)) {
                updated.next().unwrap().1.clone()
            } else {
                reader.get_at(index)
            });
        }

        let pushed = self.vec.pushed();
        for index in from.max(stored_len)..to {
            if unlikely(holes.peek() == Some(&&index)) {
                holes.next();
                continue;
            }
            buf.push(pushed[index - stored_len].clone());
        }
    }
}

impl<I, T, S> ReadableVec<I, T> for MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    #[inline(always)]
    fn cursor_chunk_size(&self) -> usize {
        self.vec.cursor_chunk_size()
    }

    #[inline(always)]
    fn collect_one_at(&self, index: usize) -> Option<T> {
        if index >= self.vec.len() || self.holes().contains(&index) {
            return None;
        }
        self.updated
            .current
            .get(&index)
            .cloned()
            .or_else(|| self.vec.collect_one_at(index))
    }

    #[inline(always)]
    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
        if !self.has_mutations() {
            self.vec.read_into_at(from, to, buf);
            return;
        }
        let to = to.min(self.vec.len());
        if from >= to {
            return;
        }
        buf.reserve(to - from);
        self.read_mutated_into(from, to, buf);
    }

    #[inline]
    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        if !self.has_mutations() {
            self.vec.read_sorted_into_at(indices, out);
            return;
        }
        let indices = &indices[..indices.partition_point(|&i| i < self.vec.len())];
        let (Some(&first), Some(&last)) = (indices.first(), indices.last()) else {
            return;
        };
        out.reserve(indices.len());
        if last - first < indices.len() && indices.len() > 1 {
            // Merge dense requests with mutations. Sparse requests retain
            // tree lookups rather than walking mutations across large gaps.
            let mut holes = self.holes().range(first..=last).peekable();
            let mut updates = self.updated.current.range(first..=last).peekable();
            let reader = self.vec.reader();
            let stored_len = self.vec.stored_len();
            let pushed = self.vec.pushed();
            for &index in indices {
                while holes.peek().is_some_and(|&&hole| hole < index) {
                    holes.next();
                }
                if holes.peek() == Some(&&index) {
                    continue;
                }
                while updates.peek().is_some_and(|&(&key, _)| key < index) {
                    updates.next();
                }
                let value = if let Some(&(&key, value)) = updates.peek()
                    && key == index
                {
                    value.clone()
                } else if index < stored_len {
                    reader.get_at(index)
                } else {
                    pushed[index - stored_len].clone()
                };
                out.push(value);
            }
            return;
        }
        for &index in indices {
            if let Some(value) = self.collect_one_at(index) {
                out.push(value);
            }
        }
    }
}
