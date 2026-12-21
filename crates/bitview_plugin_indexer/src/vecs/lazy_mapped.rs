use std::{convert::Infallible, marker::PhantomData, sync::Arc};

use bitview_primitives::Version;
use schemars::JsonSchema;
use vecdb::{
    AnyVec, Formattable, READ_CHUNK_SIZE, ReadableBoxedVec, ReadableCloneableVec, ReadableVec,
    TypedVec, VecIndex, VecValue, read_batches,
};

/// Chunked transform backing [`LazyMappedVec`].
pub trait ChunkMapper<S: VecValue, T: VecValue>: Clone + Send + Sync + 'static {
    fn version(&self) -> Version;

    fn max_chunk_size(&self) -> usize {
        READ_CHUNK_SIZE
    }

    fn map_one(&self, src: S) -> Option<T>;

    /// Maps `src` into `out`. Returns `false` if mapping stopped early (short read on error),
    /// `true` if every element in `src` was emitted.
    fn map_batch(&self, src: &[S], out: &mut Vec<T>) -> bool;
}

/// Generic chunk-mapped lazy `ReadableVec` over a single source column.
pub struct LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
{
    name: Arc<str>,
    base_version: Version,
    source: ReadableBoxedVec<I, S>,
    mapper: M,
    _marker: PhantomData<T>,
}

impl<I, S, T, M> Clone for LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
    M: Clone,
{
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            base_version: self.base_version,
            source: self.source.clone(),
            mapper: self.mapper.clone(),
            _marker: PhantomData,
        }
    }
}

impl<I, S, T, M> LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
    M: ChunkMapper<S, T>,
{
    pub(crate) fn new(
        name: impl Into<Arc<str>>,
        base_version: Version,
        source: &(impl ReadableCloneableVec<I, S> + ?Sized),
        mapper: M,
    ) -> Self {
        Self {
            name: name.into(),
            base_version,
            source: source.read_only_boxed_clone(),
            mapper,
            _marker: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> &ReadableBoxedVec<I, S> {
        &self.source
    }

    pub(crate) fn mapper(&self) -> &M {
        &self.mapper
    }

    #[inline]
    fn try_walk_chunks<const CLEAR: bool, Acc, E>(
        &self,
        from: usize,
        to: usize,
        chunk_size: usize,
        out: &mut Vec<T>,
        mut acc: Acc,
        mut on_chunk: impl FnMut(Acc, usize, &mut Vec<T>) -> Result<Acc, E>,
    ) -> Result<Acc, E> {
        let end = to.min(self.len());
        let mut raw = Vec::new();
        for (at, chunk_end) in read_batches(from, end, chunk_size) {
            raw.clear();
            self.source.read_into_at(at, chunk_end, &mut raw);
            if CLEAR {
                out.clear();
            }
            let complete = self.mapper.map_batch(&raw, out);
            acc = on_chunk(acc, at, out)?;
            if !complete {
                break;
            }
        }
        Ok(acc)
    }

    fn for_each_mapped_chunk(&self, from: usize, to: usize, f: &mut dyn FnMut(usize, &[T])) {
        let mut out = Vec::new();
        let Ok(()) = self.try_walk_chunks::<true, (), Infallible>(
            from,
            to,
            self.cursor_chunk_size().clamp(1, READ_CHUNK_SIZE),
            &mut out,
            (),
            |(), at, out| {
                if !out.is_empty() {
                    f(at, out);
                }
                Ok(())
            },
        );
    }

    #[inline]
    fn try_fold_chunks<Acc, E>(
        &self,
        from: usize,
        to: usize,
        acc: Acc,
        mut fold: impl FnMut(Acc, T) -> Result<Acc, E>,
    ) -> Result<Acc, E> {
        let mut out = Vec::new();
        self.try_walk_chunks::<true, Acc, E>(
            from,
            to,
            self.cursor_chunk_size(),
            &mut out,
            acc,
            |mut acc, _, chunk| {
                for value in chunk.drain(..) {
                    acc = fold(acc, value)?;
                }
                Ok(acc)
            },
        )
    }
}

impl<I, S, T, M> AnyVec for LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
    M: ChunkMapper<S, T>,
{
    fn version(&self) -> Version {
        self.base_version + self.source.version() + self.mapper.version()
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn len(&self) -> usize {
        self.source.len()
    }

    fn is_mutable(&self) -> bool {
        self.source.is_mutable()
    }

    vecdb::any_vec_type_methods!(I, T);
}

impl<I, S, T, M> TypedVec for LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
    M: ChunkMapper<S, T>,
{
    type I = I;
    type T = T;
}

impl<I, S, T, M> ReadableVec<I, T> for LazyMappedVec<I, S, T, M>
where
    I: VecIndex,
    S: VecValue,
    T: VecValue,
    M: ChunkMapper<S, T>,
{
    fn cursor_chunk_size(&self) -> usize {
        self.source
            .cursor_chunk_size()
            .clamp(1, self.mapper.max_chunk_size())
    }

    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<T>) {
        let end = to.min(self.len());
        buf.reserve(end.saturating_sub(from));
        let Ok(()) = self.try_walk_chunks::<false, (), Infallible>(
            from,
            end,
            self.cursor_chunk_size(),
            buf,
            (),
            |(), _, _| Ok(()),
        );
    }

    vecdb::chunk_read_methods!(T, Self::for_each_mapped_chunk, Self::try_fold_chunks);

    fn collect_one_at(&self, index: usize) -> Option<T> {
        let src = self.source.collect_one_at(index)?;
        self.mapper.map_one(src)
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        let len = self.len();
        let indices = &indices[..indices.partition_point(|&i| i < len)];
        let src = self.source.read_sorted_at(indices);
        self.mapper.map_batch(&src, out);
    }

    fn prefetch_all_at(&self, indices: &[usize]) {
        self.source.prefetch_all_at(indices);
    }
}

bitview_traversable::leaf!([I: VecIndex, S: VecValue, T, M] LazyMappedVec<I, S, T, M> where
    T: VecValue + Formattable + JsonSchema,
    M: ChunkMapper<S, T>,
);
