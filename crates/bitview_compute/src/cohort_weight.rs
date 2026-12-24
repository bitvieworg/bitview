use bitview_cohort::AgeRange;
use bitview_primitives::{BoundedRatio, Height};
use vecdb::{Cursor, ReadableVec};

/// An undefined weight moves nothing (as in `WeightedCohortState::new`): its coins count on the
/// unweighted side.
pub fn cohort_weight(value: BoundedRatio) -> BoundedRatio {
    if value.is_nan() {
        BoundedRatio::ZERO
    } else {
        value
    }
}

/// One block's cohort weights, read through cursors over blocks every weight covers: a per-block
/// loop decodes each page once instead of once per block.
pub fn collect_cohort_weights<V: ReadableVec<Height, BoundedRatio>, T: From<BoundedRatio>>(
    height: Height,
    weights: &mut AgeRange<Cursor<'_, Height, BoundedRatio, V>>,
) -> AgeRange<T> {
    AgeRange::from_fn(|age| {
        let weight = age.select_mut(weights).get(usize::from(height));
        cohort_weight(weight.expect("validated weight range")).into()
    })
}
