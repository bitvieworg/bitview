mod compute;
mod import;
mod ranges;
mod vecs;

pub(crate) use compute::{Tallied, Valued};
pub use vecs::Vecs;

use bitview_plugin::SeriesAlias;

use crate::distribution::Ranking;

const EFFECTIVE_FEE_RATE: &str = "tx_effective_fee_rate";

/// v0.13.0's ids of the effective fee rate's ends, named as extrema though they were these
/// estimates: the same series, still at the places it had them.
pub(crate) fn aliases() -> Vec<SeriesAlias> {
    ["min", "max"]
        .map(|stat| {
            SeriesAlias::server_only(
                format!("{EFFECTIVE_FEE_RATE}_{stat}"),
                format!("{EFFECTIVE_FEE_RATE}_{}", Ranking::Weighted.stat_name(stat)),
            )
        })
        .to_vec()
}
