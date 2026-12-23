mod compute;
mod import;
mod ranges;
mod vecs;

pub use compute::BlockComponents;
pub(crate) use compute::{Tallied, Valued};
pub use vecs::Vecs;

use bitview_plugin::SeriesAlias;

const EFFECTIVE_FEE_RATE: &str = "tx_effective_fee_rate";

/// v0.13.0's ids of the effective fee rate's ends, named as extrema though they were these
/// estimates: the same series, still at the places it had them.
pub(crate) fn aliases() -> Vec<SeriesAlias> {
    [("min", "low"), ("max", "high")]
        .map(|(was, end)| {
            SeriesAlias::server_only(
                format!("{EFFECTIVE_FEE_RATE}_{was}"),
                format!("{EFFECTIVE_FEE_RATE}_{end}_estimate"),
            )
        })
        .to_vec()
}
