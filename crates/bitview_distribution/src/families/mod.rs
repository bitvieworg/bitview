//! One cohort's stored series and their public views, shared by the cohort plugins. Each takes
//! the cohort's series name (`age_1d_to_1w_supply`, `balance_1_to_10_btc_supply`); its
//! stored series add a suffix (`_sats`, `_cumulative`).

mod count_with_deltas;
mod cumulative_fiat;
mod cumulative_quantity;
mod cumulative_value;
mod fiat;
mod supply;

pub use count_with_deltas::CountWithDeltas;
pub use cumulative_fiat::CumulativeFiat;
pub use cumulative_quantity::CumulativeQuantity;
pub use cumulative_value::{CumulativeValue, CumulativeValueCents};
pub use fiat::Fiat;
pub use supply::Supply;

use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::{Database, PcoVecValue};

use bitview_vecs::{CachedSeries, IndexSources, import_windowed};

/// A stored series that trailing windows are made from.
pub(crate) fn import_stored<T: PcoVecValue>(
    db: &Database,
    name: &str,
    version: Version,
    indexes: &IndexSources,
) -> Result<CachedSeries<T>> {
    import_windowed(db, name, version + Version::TWO, indexes)
}
