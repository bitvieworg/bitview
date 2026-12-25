use bitview_primitives::leads;
use bitview_cohort::{CohortContext, CohortId};
use bitview_distribution::{
    families::{CumulativeValue, CumulativeValueCents},
    metrics::{CreationCohort, ShareTotals, derived::remainder},
    state::RealizedOps,
};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{CentsSquaredSats, CoinDays};
use bitview_traversable::Traversable;
use bitview_vecs::{
    CumulativeState, LazyIndexedVec, LazyValuePerBlockCumulativeRolling, LazyWindowStartVec,
    PerBlockCumulativeRolling, SatsCents, shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Cents, CentsSats, Height, Sats, Version};
use vecdb::{
    BytesVecValue, Database, ImportableVec, ReadableBoxedVec, Rw, StorageMode, WritableVec, ZstdVec,
};

use derive_more::{Deref, DerefMut};

use crate::state::{RealizedState, UTXOCohortState};

const AGED_OUT_VERSION: Version = Version::new(5);

/// One UTXO age range: a creation cohort plus what only disjoint age bands have.
#[derive(Deref, DerefMut, Traversable)]
#[traversable(client = "CreationCohort")]
pub struct RangeVecs<M: StorageMode = Rw> {
    #[deref]
    #[deref_mut]
    #[traversable(flatten)]
    cohort: CreationCohort<M>,
    /// Amount of unspent bitcoin that ages out of the range during the
    /// represented block interval.
    #[traversable(wrap = "supply", rename = "aged_out")]
    #[traversable(lead = "Aged out: bitcoin that left an age range by growing older, unspent.")]
    #[traversable(group = Supply)]
    aged_out: LazyValuePerBlockCumulativeRolling,
    #[traversable(hidden)]
    pub(crate) aged_out_sources:
        SatsCents<PerBlockCumulativeRolling<Sats, M>, PerBlockCumulativeRolling<Cents, M>>,
    /// Coin days created in the range: its supply held for the block's
    /// duration, supply crossing into an older range counted in each range for its time there,
    /// one coin day per BTC per day.
    #[traversable(wrap = "activity", rename = "coindays_created")]
    #[traversable(lead = leads::COIN_DAYS_CREATED)]
    #[traversable(group = Readiness)]
    pub coindays_created: PerBlockCumulativeRolling<CoinDays, M>,
    /// Value of the outputs spent in each block whose spending price is greater than or equal to
    /// their creation price; USD at the spending block's spot price. Counted from the first price
    /// on (block 74,641): with the volume in loss, the running total is less than the whole by what
    /// moved before.
    #[traversable(wrap = "activity/transfer_volume", rename = "in_profit", priced)]
    #[traversable(lead = leads::TRANSFER_VOLUME_IN_PROFIT)]
    #[traversable(group = Activity)]
    pub transfer_volume_in_profit: CumulativeValue<M>,
    /// Value of the outputs spent in each block whose spending price is below their creation
    /// price; USD at the spending block's spot price.
    #[traversable(wrap = "activity/transfer_volume", rename = "in_loss", priced)]
    #[traversable(lead = leads::TRANSFER_VOLUME_IN_LOSS)]
    #[traversable(group = Activity)]
    pub transfer_volume_in_loss: CumulativeValueCents<M>,
    #[traversable(hidden)]
    pub raw: RawSources<M>,
}

/// Exact raw accounting inputs of an age range, for the aggregated cohorts and the weighted
/// models. Zstd: u128 values that pco cannot encode, read only sequentially.
#[derive(Traversable)]
pub struct RawSources<M: StorageMode = Rw> {
    /// Raw sum of creation price in cents per BTC multiplied by unspent
    /// satoshis. Dividing by 100,000,000 converts it to realized
    /// capitalization in cents; dividing by unspent satoshis gives realized
    /// price in cents per BTC.
    pub cap: M::Stored<ZstdVec<Height, CentsSats>>,
    /// Raw sum of squared creation price in cents per BTC multiplied by
    /// unspent satoshis. Dividing it by the raw creation-price-times-satoshis
    /// sum gives capitalized price in cents per BTC.
    pub capitalized_cap: M::Stored<ZstdVec<Height, CentsSquaredSats>>,
    /// Exact running total of realized profit.
    pub profit: M::Stored<ZstdVec<Height, CentsSats>>,
    /// Exact running total of realized loss.
    pub loss: M::Stored<ZstdVec<Height, CentsSats>>,
    /// Exact running total of peak regret.
    pub peak_regret: M::Stored<ZstdVec<Height, CentsSats>>,
    /// The last totals of profit, loss and peak regret.
    last: M::WriteOnly<[CumulativeState<CentsSats>; 3]>,
}

impl RangeVecs {
    pub(crate) fn import(
        db: &Database,
        cohort: CohortId,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        spot_price: &ReadableBoxedVec<Height, Cents>,
        totals: ShareTotals<'_>,
    ) -> Result<Self> {
        let full_name = CohortContext::Utxo.full_name(cohort);
        let aged_out_version = version + AGED_OUT_VERSION;
        let aged_out_name = format!("{full_name}_aged_out_supply");
        let aged_out_sources = SatsCents {
            sats: PerBlockCumulativeRolling::import(
                db,
                &format!("{aged_out_name}_raw_sats"),
                aged_out_version + Version::ONE,
                mappings,
                window_starts,
            )?,
            cents: PerBlockCumulativeRolling::import(
                db,
                &format!("{aged_out_name}_raw_cents"),
                aged_out_version + Version::ONE,
                mappings,
                window_starts,
            )?,
        };
        let aged_out = LazyValuePerBlockCumulativeRolling::from_cumulative_sources(
            &aged_out_name,
            aged_out_version,
            &aged_out_sources.sats.cumulative.height,
            &aged_out_sources.cents.cumulative.height,
            mappings,
            window_starts,
        );
        let coindays_created = PerBlockCumulativeRolling::import(
            db,
            &format!("{full_name}_coindays_created"),
            version + Version::TWO,
            mappings,
            window_starts,
        )?;
        let name = |metric: &str| CohortContext::Utxo.metric_name(cohort, metric);
        let volume_version = version + Version::ONE;
        let raw = RawSources {
            cap: import_raw(db, cohort, "cap_raw", version)?,
            capitalized_cap: import_raw(db, cohort, "capitalized_cap_raw", version)?,
            profit: import_raw(db, cohort, "realized_profit_cumulative_raw", version)?,
            loss: import_raw(db, cohort, "realized_loss_cumulative_raw", version)?,
            peak_regret: import_raw(db, cohort, "peak_regret_cumulative_raw", version)?,
            last: Default::default(),
        };
        let creation = CreationCohort::import(
            db,
            cohort,
            version,
            mappings,
            window_starts,
            spot_price,
            totals,
        )?;
        let transfer_volume_in_profit = CumulativeValue::import_from_first_price(
            db,
            &name("transfer_volume_in_profit"),
            volume_version,
            mappings,
            window_starts,
        )?;
        // Every spent coin is stored in profit or in loss, before the first price in profit: the
        // loss side's sats are what the stored profit leaves.
        let transfer_volume_in_loss = CumulativeValueCents::import(
            db,
            &name("transfer_volume_in_loss"),
            volume_version,
            &LazyIndexedVec::new(
                &name("transfer_volume_in_loss_cumulative_sats_source"),
                volume_version,
                creation.activity.transfer_volume.sats.cumulative_source(),
                transfer_volume_in_profit.sats.cumulative_source(),
                remainder,
            ),
            mappings,
            window_starts,
        )?;
        Ok(Self {
            cohort: creation,
            aged_out,
            aged_out_sources,
            coindays_created,
            transfer_volume_in_profit,
            transfer_volume_in_loss,
            raw,
        })
    }

    /// The tick before the block's spends: supply aging out of the range and coin days created.
    #[inline(always)]
    pub(crate) fn push_tick(&mut self, aged_out: Sats, coindays_created: CoinDays, price: Cents) {
        debug_assert!(!price.is_nan(), "NaN spot price");
        self.aged_out_sources.sats.push_block(aged_out);
        self.aged_out_sources
            .cents
            .push_block(aged_out.value_at(price));
        self.coindays_created.push_block(coindays_created);
    }

    #[inline(always)]
    pub(crate) fn push(&mut self, state: &mut UTXOCohortState<RealizedState>, price: Cents) {
        self.cohort.push(state, price);
        let realized = &state.realized;
        let (in_profit, in_loss) = realized.sent_split();
        debug_assert_eq!(
            in_profit + in_loss,
            state.sent,
            "the in-loss volume is read as what profit leaves"
        );
        self.transfer_volume_in_profit
            .push_block(in_profit, in_profit.value_at(price));
        self.transfer_volume_in_loss
            .push_block(in_loss.value_at(price));
        self.raw.cap.push(realized.cap_raw());
        self.raw
            .capitalized_cap
            .push(realized.capitalized_cap_raw());
        let [profit, loss, peak_regret] = &mut self.raw.last;
        profit.push(&mut self.raw.profit, realized.profit_raw());
        loss.push(&mut self.raw.loss, realized.loss_raw());
        peak_regret.push(
            &mut self.raw.peak_regret,
            CentsSats::new(realized.peak_regret_raw()),
        );
    }
}

fn import_raw<T: BytesVecValue>(
    db: &Database,
    cohort: CohortId,
    name: &str,
    version: Version,
) -> Result<ZstdVec<Height, T>> {
    Ok(ZstdVec::import(
        db,
        &CohortContext::Utxo.metric_name(cohort, name),
        version + Version::TWO,
    )?)
}
