use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{
    CentsFract, Count, Dollars, Float, Height, Multiple, PartsPerMillion32, SatsFract,
};
use bitview_traversable::{RunningTotal, State};
use bitview_vecs::{
    LazyFlow, LazyFlowRatio, LazyIndexedVec, LazyPerBlock, LazyPercentCumulativeRolling,
    LazyWindowStartVec, Price, Resolutions, ValuePerBlockCumulativeRolling, ValuePerBlockFull,
    first_price_height,
    ops::{OneMinusPpm, Quotient},
    shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Cents, Sats, Version};
use vecdb::{
    BinaryTransform, Database, DeltaSub, Ident, LazyDeltaVec, LazyVec, ReadableCloneableVec,
    ReverseOperands, VecIndex,
};

use super::{Vecs, vecs::AverageFee};

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let coinbase = ValuePerBlockCumulativeRolling::import(
            db,
            "coinbase",
            version,
            mappings,
            window_starts,
        )?;
        let subsidy = ValuePerBlockCumulativeRolling::import(
            db,
            "subsidy",
            version,
            mappings,
            window_starts,
        )?;
        let fees = ValuePerBlockFull::import(db, "fees", version, mappings, window_starts)?;
        let fee_average = average_fee(version, &fees, mappings);
        let fee_average_windows = average_fee_windows(version, &fees, mappings, window_starts);
        let puell_source = LazyIndexedVec::new(
            "puell_multiple_source",
            version,
            &subsidy.sum._24h.cents.height,
            &subsidy.sum._1y.cents.height,
            |_, day: Cents, year: Cents| Multiple::from(365.0 * f64::from(day) / f64::from(year)),
        );
        let puell_multiple = LazyPerBlock::from_height_source::<Ident>(
            "puell_multiple",
            version,
            &puell_source,
            mappings,
        );

        // PlanB's stock and flow: every coin mined so far, and the past year's.
        let stock_to_flow_source = LazyIndexedVec::new(
            "stock_to_flow_source",
            version,
            subsidy.cumulative.sats.resolutions.height_source(),
            &subsidy.sum._1y.sats.height,
            |_, stock: Sats, flow: Sats| Float::from(stock_to_flow(stock, flow)),
        );
        let stock_to_flow = LazyPerBlock::from_height_source::<Ident>(
            "stock_to_flow",
            version,
            &stock_to_flow_source,
            mappings,
        );
        let stock_to_flow_price = Price::from_height_source(
            "stock_to_flow_price",
            version,
            &LazyIndexedVec::new(
                "stock_to_flow_price_cents_source",
                version,
                subsidy.cumulative.sats.resolutions.height_source(),
                &subsidy.sum._1y.sats.height,
                |_, stock: Sats, flow: Sats| Cents::from(planb_price_cents(stock, flow)),
            ),
            mappings,
        );

        // Claimed subsidy over coinbase, so an underclaimed coinbase stays within 0..=100%;
        // the coinbase is read first.
        let subsidy_share = LazyPercentCumulativeRolling::from_cumulative_ratio::<
            Sats,
            Sats,
            ReverseOperands<Quotient<PartsPerMillion32>>,
        >(
            "subsidy_share",
            version,
            coinbase.cumulative.sats.resolutions.height_source(),
            subsidy.cumulative.sats.resolutions.height_source(),
            window_starts,
            mappings,
        );
        let fee_share = LazyPercentCumulativeRolling::from_lazy_source::<OneMinusPpm>(
            "fee_share",
            version,
            &subsidy_share,
        );
        Ok(Vecs {
            coinbase,
            subsidy,
            puell_multiple,
            stock_to_flow,
            stock_to_flow_price,
            fees,
            fee_average,
            fee_average_windows,
            unclaimed: ValuePerBlockCumulativeRolling::import(
                db,
                "unclaimed_rewards",
                version,
                mappings,
                window_starts,
            )?,
            fee_share,
            subsidy_share,
        })
    }
}

/// Transactions but the coinbases before the first exchange price (block 74,641).
const PAYMENTS_BEFORE_PRICES: u64 = 29_502;

fn average_fee(
    version: Version,
    fees: &ValuePerBlockFull,
    mappings: &MappingsVecs,
) -> AverageFee<LazyFlowRatio<Sats, Count, SatsFract>, LazyFlowRatio<Cents, Count, Dollars>> {
    let txs = mappings.transaction_count_source();
    let flow = |name, payments: fn(Height, Count) -> Count| {
        let payments = LazyVec::new(name, version, txs.read_only_boxed_clone(), payments);
        let total = Resolutions::<_, RunningTotal>::from_source(name, &payments, version, mappings);
        LazyFlow::new(name, version, &total)
    };
    AverageFee {
        sats: LazyFlowRatio::new::<Quotient<SatsFract>>(
            "tx_fee_avg",
            version,
            &fees.block.sats,
            &flow("payments", payments),
        ),
        usd: LazyFlowRatio::new::<MeanDollars>(
            "tx_fee_avg_usd",
            version,
            &fees.block.cents,
            &flow("priced_payments", |height, txs| match first_price_height() {
                Some(first) if height.to_usize() >= first => Count::from(
                    u64::from(payments(height, txs)) - PAYMENTS_BEFORE_PRICES,
                ),
                _ => Count::from(0u64),
            }),
        ),
    }
}

fn average_fee_windows(
    version: Version,
    fees: &ValuePerBlockFull,
    mappings: &MappingsVecs,
    window_starts: &Windows<&LazyWindowStartVec>,
) -> Windows<AverageFee<LazyPerBlock<SatsFract, State>, LazyPerBlock<Dollars, State>>> {
    let txs = mappings.transaction_count_source();
    let total = LazyVec::new("payments", version, txs.read_only_boxed_clone(), payments);
    window_starts.zip_with_suffix(&fees.sum, |suffix, start, fees| {
        let name = format!("tx_fee_avg_{suffix}");
        let payments = LazyDeltaVec::<Height, Count, Count, DeltaSub>::new(
            &format!("payments_{suffix}"),
            version,
            total.read_only_boxed_clone(),
            start.read_only_boxed_clone(),
        );
        let sats = LazyIndexedVec::new(
            &format!("{name}_source"),
            version,
            &fees.sats.height,
            &payments,
            |_, fees: Sats, payments: Count| Quotient::<SatsFract>::apply(fees, payments),
        );
        // (A window has dollars once all of it is priced, so all its payments are.)
        let usd = LazyIndexedVec::new(
            &format!("{name}_usd_source"),
            version,
            &fees.cents.height,
            &payments,
            |_, fees: Cents, payments: Count| MeanDollars::apply(fees, payments),
        );
        AverageFee {
            sats: LazyPerBlock::from_height_source::<Ident>(&name, version, &sats, mappings),
            usd: LazyPerBlock::from_height_source::<Ident>(&format!("{name}_usd"), version, &usd, mappings),
        }
    })
}

/// The transactions through a block but the coinbases, one a block.
fn payments(height: Height, txs: Count) -> Count {
    Count::from(u64::from(txs) - (height.to_usize() as u64 + 1))
}

struct MeanDollars;

impl BinaryTransform<Cents, Count, Dollars> for MeanDollars {
    fn apply(cents: Cents, count: Count) -> Dollars {
        Dollars::from(CentsFract::from(f64::from(cents) / u64::from(count) as f64))
    }
}

/// The coins mined so far over the past year's; NaN while that year reaches back to the first
/// block (2009): its flow is then every coin mined, not a year's.
fn stock_to_flow(stock: Sats, flow: Sats) -> f64 {
    if flow >= stock {
        return f64::NAN;
    }
    f64::from(stock) / f64::from(flow)
}

/// PlanB's model price in cents (PlanB, 2019, "Modeling Bitcoin Value with Scarcity"): market value
/// `exp(14.6) · SF^3.3` dollars, his published coefficients, over the stock. NaN where that passes
/// what [`Cents`] hold (testnet3 mines a few hundred sats a block): their cap would read as a price.
fn planb_price_cents(stock: Sats, flow: Sats) -> f64 {
    let market_value = 14.6f64.exp() * stock_to_flow(stock, flow).powf(3.3);
    let cents = market_value / (f64::from(stock) / 100_000_000.0) * 100.0;
    if cents < f64::from(Cents::MAX_FINITE) { cents } else { f64::NAN }
}
