use bitview_traversable::State;
use bitview_primitives::Dollars;

use crate::{Fiat, LazyPerBlock, PricedDeltaFromHeight, PricedDeltaUsd};

/// A dollar level's change over a window, in cents and dollars: NaN until it and the value before
/// it are priced.
pub type LazyDeltaFiatFromHeight<S, C> =
    Fiat<PricedDeltaFromHeight<S, C>, PricedDeltaUsd<LazyPerBlock<Dollars, State, C>>>;
