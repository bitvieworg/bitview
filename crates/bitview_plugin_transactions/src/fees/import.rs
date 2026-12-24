use bitview_plugin_indexer::Indexer;
use bitview_primitives::Count;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{
    LazyIndexedVec, LazyPercentCumulativeRolling, LazyWindowStartVec, OpenPeriods,
    ValuePerBlockCumulativeRolling, import_windowed, ops::Quotient, shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{FeeRate, Height, PartsPerMillion32, Sats, VSize, Version};
use vecdb::{Database, ImportableVec, PcoVec, ReadableCloneableVec};

use super::{
    Vecs,
    ranges::Ranges,
    vecs::{EffectiveFeeRate, Fee},
};
use crate::{
    distribution::{CountedDistribution, RateDistribution},
    flagged::{Classified, Totals},
};

const EFFECTIVE_FEE_RATE: &str = "tx_effective_fee_rate";

/// Bump this when fee/feerate aggregation logic changes (e.g., skip coinbase, skip zero-fee).
const VERSION: Version = Version::new(5);
/// Bump this when chunking changes (`bitview_cpfp::Cluster::linearize`, or the weights it measures
/// over) or `bitview_cpfp::role` does: effective rates and CPFP roles.
const CHUNK_VERSION: Version = Version::new(6);

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        totals: Totals<
            '_,
            impl ReadableCloneableVec<Height, Count>,
            impl ReadableCloneableVec<Height, Sats>,
        >,
        book: &OpenPeriods,
    ) -> Result<Self> {
        let fee_version = version + VERSION;
        let cpfp_role = |flag, kind| {
            Classified::import(
                db,
                flag,
                kind,
                version + CHUNK_VERSION,
                mappings,
                window_starts,
                totals,
            )
        };

        let fee = Fee {
            tx: PcoVec::import(db, "tx_fee", fee_version)?,
            distribution: CountedDistribution::import(
                db,
                "tx_fee",
                fee_version,
                mappings,
                &mappings.height.tx_count,
                // A block's coinbase pays no fee.
                |_, fee, txs| (u64::from(txs) > 1).then_some(fee),
                book,
            )?,
        };
        let rate_version = fee_version + CHUNK_VERSION;
        let effective_fee_rate = EffectiveFeeRate {
            tx: PcoVec::import(db, EFFECTIVE_FEE_RATE, rate_version)?,
            distribution: RateDistribution::import(
                db,
                EFFECTIVE_FEE_RATE,
                rate_version,
                book,
            )?,
        };
        let fee_rate = LazyIndexedVec::new(
            "tx_fee_rate",
            fee_version,
            &fee.tx,
            &*indexer.vecs().transactions.weight,
            (|_, fee, weight| FeeRate::from((fee, VSize::from(weight)))) as fn(_, _, _) -> _,
        );

        let total_cumulative = import_windowed(db, "fee_total_cumulative", fee_version, mappings)?;
        let above_cheapest_rate = ValuePerBlockCumulativeRolling::import(
            db,
            "fees_above_cheapest_rate",
            version,
            mappings,
            window_starts,
        )?;
        let above_cheapest_rate_share = LazyPercentCumulativeRolling::from_cumulative_ratio::<
            Sats,
            Sats,
            Quotient<PartsPerMillion32>,
        >(
            "fees_above_cheapest_rate_share",
            version,
            above_cheapest_rate.cumulative.sats.resolutions.height_source(),
            &total_cumulative,
            window_starts,
            mappings,
        );

        Ok(Vecs {
            total: PcoVec::import(db, "fee_total", fee_version)?,
            total_cumulative,
            above_cheapest_rate,
            above_cheapest_rate_share,
            coinbase_value: PcoVec::import(db, "coinbase_value", fee_version)?,
            fee,
            fee_rate,
            effective_fee_rate,
            cpfp_parent: cpfp_role("is_cpfp_parent", "cpfp_parent_tx")?,
            cpfp_child: cpfp_role("is_cpfp_child", "cpfp_child_tx")?,
            ranges: Ranges::import(db, rate_version, mappings, window_starts)?,
        })
    }
}
