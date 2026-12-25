use bitview_primitives::choices;
use bitview_compute::{ExtremaWindow, Retained};
use bitview_traversable::Traversable;
use bitview_primitives::Cents;
use vecdb::{Rw, StorageMode};

use super::price_min_max_vecs::PriceMinMaxVecs;

#[derive(Traversable)]
#[traversable(choice = choices::FIGURE)]
pub struct Vecs<M: StorageMode = Rw> {
    /// Minimum block-level Bitcoin spot price in a trailing monotonic-time
    /// window, including the represented block. Windows start no earlier than the
    /// first exchange price (block 74,641); null before it.
    #[traversable(lead = "Lowest price of a period: the lowest price bitcoin fell to within the period, in US dollars.")]
    #[traversable(statistic = Said("The lowest"))]
    #[traversable(choice = "lowest")]
    pub min: PriceMinMaxVecs<M>,
    /// Maximum block-level Bitcoin spot price in a trailing monotonic-time
    /// window, including the represented block. Windows start no earlier than the
    /// first exchange price (block 74,641); null before it.
    #[traversable(lead = "Highest price of a period: the highest price bitcoin reached within the period, in US dollars.")]
    #[traversable(statistic = Said("The highest"))]
    #[traversable(choice = "highest")]
    pub max: PriceMinMaxVecs<M>,
    pub(super) extrema: M::WriteOnly<[Retained<ExtremaWindow<Cents>>; 3]>,
}
