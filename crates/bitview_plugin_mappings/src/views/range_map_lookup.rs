use std::iter;

use bitview_traversable::{Traversable, TreeNode, make_leaf};
use rangeindex::SharedRangeMap;
use schemars::JsonSchema;
use vecdb::{
    AnyExportableVec, AnyVec, Formattable, ReadableBoxedVec, ReadableCloneableVec, ReadableVec,
    TypedVec, VecIndex, VecValue, Version,
};

/// Reverse lookups through resident boundaries, bounded by the source domain.
/// The source supplies metadata only; its values are never read. The map must
/// cover every source index and share the source's publication/update protocol.
#[derive(Clone)]
pub struct RangeMapLookupVec<I: VecIndex, T: VecIndex + VecValue> {
    mapping: SharedRangeMap<I, T>,
    source: ReadableBoxedVec<I, T>,
}

impl<I: VecIndex, T: VecIndex + VecValue> RangeMapLookupVec<I, T> {
    pub(crate) fn new(
        mapping: SharedRangeMap<I, T>,
        source: &(impl ReadableCloneableVec<I, T> + ?Sized),
    ) -> Self {
        Self {
            mapping,
            source: source.read_only_boxed_clone(),
        }
    }

    fn read_indices(&self, indices: impl IntoIterator<Item = usize>, out: &mut Vec<T>) {
        let len = self.visible_len();
        let mapping = self.mapping.load();
        let mut cursor = mapping.cursor();
        out.extend(
            indices
                .into_iter()
                .take_while(|&index| index < len)
                .map(|index| {
                    cursor
                        .get(I::from(index))
                        .expect("range map must cover every source index")
                }),
        );
    }
}

impl<I: VecIndex, T: VecIndex + VecValue> AnyVec for RangeMapLookupVec<I, T> {
    fn version(&self) -> Version {
        self.source.version()
    }

    fn name(&self) -> &str {
        self.source.name()
    }

    fn len(&self) -> usize {
        self.source.len()
    }

    fn is_mutable(&self) -> bool {
        self.source.is_mutable()
    }

    fn visible_len(&self) -> usize {
        self.source.visible_len()
    }

    fn index_type_name(&self) -> &'static str {
        self.source.index_type_name()
    }

    fn value_size(&self) -> usize {
        self.source.value_size()
    }

    fn value_type_name(&self) -> &'static str {
        self.source.value_type_name()
    }
}

impl<I: VecIndex, T: VecIndex + VecValue> TypedVec for RangeMapLookupVec<I, T> {
    type I = I;
    type T = T;
}

impl<I: VecIndex, T: VecIndex + VecValue> ReadableVec<I, T> for RangeMapLookupVec<I, T> {
    fn read_into_at(&self, from: usize, to: usize, out: &mut Vec<T>) {
        out.reserve(to.min(self.visible_len()).saturating_sub(from));
        self.read_indices(from..to, out);
    }

    fn collect_one_at(&self, index: usize) -> Option<T> {
        if index >= self.visible_len() {
            return None;
        }
        self.mapping.load().get(I::from(index))
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        out.reserve(indices.len());
        self.read_indices(indices.iter().copied(), out);
    }
}

impl<I: VecIndex, T> Traversable for RangeMapLookupVec<I, T>
where
    T: VecIndex + VecValue + Formattable + JsonSchema,
{
    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        iter::once(self as &dyn AnyExportableVec)
    }

    fn to_tree_node(&self) -> TreeNode {
        make_leaf(self)
    }
}
