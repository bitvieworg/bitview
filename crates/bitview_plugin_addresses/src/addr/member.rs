use bitview_primitives::{choices, leads};
use bitview_cohort::{AddressTypeId, Vintage};
use bitview_distribution::families::{CountWithDeltas, Supply};
use bitview_plugin::Retired;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Count, Index, PartsPerMillion32, notes};
use bitview_traversable::{AtLastBlock, RunningTotal, State, Traversable, Whole};
use bitview_vecs::{
    CachedSeries, CumulativeSource, DayVec, LazyFlow, LazyIndexedVec, LazyPerBlock,
    LazyPercentCumulativeRolling, LazyPercentPerBlock, LazyPreviousDeltaVec,
    LazyRollingAvgsFromHeight, LazyRollingSumsFromHeight, LazyWindowStartVec, OpenPeriods,
    PerBlockCumulativeRolling, Resolutions, import_cached, import_windowed,
    ops::Quotient, shapes::Windows,
};
use bitview_error::Result;
use bitview_primitives::{Bitcoin, Cents, Dollars, Height, Sats, Version};
use vecdb::{
    AnyStoredVec, BinaryTransform, Database, Ident, PrintableIndex, ReadableBoxedVec, ReadableCloneableVec, ReadableVec,
    Rw, StorageMode, WritableVec,
};

use super::{BlockActivityCounts, MemberState, ReuseState, YearSats};
use crate::days::KINDS;

/// The sums of the blocks' counts of different addresses, served until they were seen to count an
/// address once for every block it was in; and the periods of the kinds without a day's own count.
pub fn retired() -> Vec<Retired> {
    let types = AddressTypeId::ALL.iter().map(|id| format!("{}_", id.key()));
    let kinds = [
        ("sending", true),
        ("receiving", true),
        ("bidirectional", true),
        ("active", true),
        ("reactivated", false),
        ("active_reused", false),
        ("active_respent", false),
        ("active_exposed", false),
    ];
    std::iter::once(String::new())
        .chain(types)
        .flat_map(|prefix| kinds.map(|(kind, by_day)| (format!("{prefix}{kind}_address_count"), by_day)))
        .flat_map(|(count, by_day)| {
            let average = |window| ("the average per block", format!("{count}_avg_{window}"), Index::Day1);
            let day = by_day.then(|| ("the day's different addresses", count.clone(), Index::Day1));
            let sums = [
                ("cumulative", "24h"),
                ("sum_24h", "24h"),
                ("sum_1w", "1w"),
                ("sum_1m", "1m"),
                ("sum_1y", "1y"),
            ]
            .map(|(suffix, window)| Retired {
                name: format!("{count}_{suffix}"),
                what: "is gone: it added up the blocks' counts, so an address used in three blocks counted three times",
                instead: day.clone().into_iter().chain([average(window)]).collect(),
            });
            let periods = (!by_day).then(|| Retired {
                name: count.clone(),
                what: "is by block only: added up over a longer period, an address used in three blocks would count three times",
                instead: vec![average("24h"), ("each block's own", count.clone(), Index::Height)],
            });
            sums.into_iter().chain(periods).collect::<Vec<_>>()
        })
        .collect()
}

pub struct ImportContext<'a> {
    pub db: &'a Database,
    pub version: Version,
    pub mappings: &'a MappingsVecs,
    pub windows: &'a Windows<&'a LazyWindowStartVec>,
    pub spot: &'a ReadableBoxedVec<Height, Cents>,
    pub open_periods: &'a OpenPeriods,
}

/// One address type's series, or every type's together (the root). A type's ids start with
/// its key (`p2pk_funded_address_count`); the root's start with the metric.
#[derive(Traversable)]
#[traversable(choice = choices::ADDRESSES, opens = reused)]
pub struct AddressVecs<M: StorageMode = Rw> {
    /// Addresses that hold at least one unspent output at the represented block.
    #[traversable(group = First)]
    #[traversable(lead = "Funded addresses: how many hold bitcoin.", unit = "Addresses.")]
    pub funded: CountWithDeltas<M>,
    /// Previously seen addresses that hold no unspent outputs at the represented
    /// block.
    #[traversable(group = First)]
    #[traversable(lead = "Empty addresses: used before, holding nothing now.", unit = "Addresses.")]
    pub empty: StoredCount<State, M>,
    /// All previously seen addresses, funded or empty.
    #[traversable(group = First)]
    #[traversable(lead = "Addresses ever used: all there have been, funded or empty.", unit = "Addresses.")]
    pub total: LazyPerBlock<Count, RunningTotal>,
    /// Addresses first observed in each block: the increase in the total address
    /// count.
    #[traversable(group = First)]
    #[traversable(lead = "New addresses: seen for the first time.", unit = "Addresses.")]
    pub new: NewAddressCount,
    #[traversable(group = First)]
    #[traversable(lead = "Active addresses: how many different addresses took part in payments.")]
    pub activity: ActivityVecs<M>,
    /// Mean balance of a funded address: the supply held by the addresses divided
    /// by the funded address count. Undefined (null) while no address is funded.
    #[traversable(group = First)]
    #[traversable(lead = "Average balance: what an address holds on average, counting only those that hold something.")]
    pub avg_balance: AvgBalance,
    /// Addresses that have received more than one output over their lifetime. The two coinbase
    /// outputs overwritten by BIP30 duplicates at heights 91,842 and 91,880 do not count as
    /// received.
    #[traversable(
        client = "Reused",
        choice,
        lead = "Reused addresses: ones that received more than once."
    )]
    #[traversable(group = Reused)]
    pub reused: ReuseVecs<M>,
    /// Addresses from which more than one output has been spent over their
    /// lifetime.
    #[traversable(client = "Respent", choice, lead = "Respent addresses: ones spent from more than once.")]
    #[traversable(group = Respent)]
    pub respent: ReuseVecs<M>,
    /// Addresses whose public key or spending script has appeared on-chain. P2PK
    /// and P2TR are exposed when funded; hashed script types become exposed when
    /// spent.
    #[traversable(note = notes::PER_ADDRESS)]
    #[traversable(choice, lead = leads::EXPOSED_ADDRESSES)]
    #[traversable(group = Exposed)]
    pub exposed: ReuseVecs<M>,
    /// The exposed supply by the calendar year its address last signed: the year of the
    /// address's last spend, or of its funding when new or after being emptied (a pay-to-key or
    /// Taproot address never spent from counts from its first funding). Funding an address more
    /// keeps its year, so a year's supply falls only when its holders sign again or rises by
    /// payments to them. Years are UTC calendar years of the block's monotonic time; the share is
    /// of the exposed supply.
    #[traversable(note = notes::PER_ADDRESS)]
    #[traversable(wrap = "exposed", lead = "Exposed bitcoin, by last signature: what exposed addresses hold, by the year they last signed. The year here is")]
    #[traversable(group = Exposed)]
    pub last_signed: Box<Vintage<PredicateSupply<M>>>,
    /// The supply the addresses hold, and the outputs they received and inputs they spent:
    /// the shares' and average balance's denominators.
    #[traversable(hidden)]
    pub(crate) supply: CachedSeries<Sats, M>,
    #[traversable(hidden)]
    outputs: CumulativeSource<Count, M>,
    #[traversable(hidden)]
    inputs: CumulativeSource<Count, M>,
}

#[derive(Traversable)]
pub struct StoredCount<W: AtLastBlock, M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub value: LazyPerBlock<Count, W>,
    #[traversable(hidden)]
    pub stored: CachedSeries<Count, M>,
}

#[derive(Clone, Traversable)]
pub struct NewAddressCount {
    /// Each block's own value.
    pub block: LazyFlow<Count>,
    /// The running total of new addresses is the address count of the same kind
    /// (`total_address_count`), not a `_cumulative` series.
    pub sum: LazyRollingSumsFromHeight<Count>,
}

/// Different addresses counted in each block, and their average per block. Blocks aren't added up:
/// an address in three of them would count three times. A kind that a day's blocks give again
/// (`day1`) has the day's own count too.
#[derive(Traversable)]
#[traversable(client = "AddressCount")]
pub struct AddressCount<M: StorageMode = Rw> {
    #[traversable(accumulation = Level, unit = "A number of different addresses.")]
    block: BlockAndDay<M>,
    #[traversable(hidden)]
    running: CumulativeSource<Count, M>,
    avg: LazyRollingAvgsFromHeight<Count>,
}

#[derive(Traversable)]
#[traversable(merge)]
struct BlockAndDay<M: StorageMode = Rw> {
    height: LazyPreviousDeltaVec<Height, Count>,
    #[traversable(flatten)]
    day1: Option<M::Stored<DayVec<Count, Whole>>>,
}

#[derive(Traversable)]
#[traversable(client = "AddressesActivity")]
#[traversable(choice = "Which ones", opens = active)]
pub struct ActivityVecs<M: StorageMode = Rw> {
    /// Distinct previously funded addresses that received an output in the
    /// represented block and held no unspent outputs when it began (an
    /// address holding only zero-value outputs is not reactivated).
    #[traversable(lead = "Reactivated addresses: how many emptied addresses received bitcoin again in the block.")]
    #[traversable(choice = "back after being empty")]
    pub reactivated: AddressCount<M>,
    /// An address counts once in the block or day, however many of its outputs, zero-value ones
    /// included, were spent.
    #[traversable(lead = "Sending addresses: how many different addresses were spent from, in the block or over the whole day.")]
    #[traversable(choice = "sending")]
    pub sending: AddressCount<M>,
    /// An address counts once in the block or day, however many outputs, zero-value ones and
    /// change included, paid it.
    #[traversable(lead = "Receiving addresses: how many different addresses were paid, in the block or over the whole day.")]
    #[traversable(choice = "receiving")]
    pub receiving: AddressCount<M>,
    /// By day, the payment and the spend can be in different blocks.
    #[traversable(lead = "Sending and receiving addresses: how many different addresses were both paid and spent from, in the block or over the whole day.")]
    #[traversable(choice = "both")]
    pub bidirectional: AddressCount<M>,
    /// An address counts once in the block or day, however often it was used: sending plus
    /// receiving minus bidirectional addresses.
    #[traversable(lead = "Each address paid or spent from counts once, in the block or over the whole day.")]
    #[traversable(choice = "all of them")]
    pub active: AddressCount<M>,
}

#[derive(Clone, Traversable)]
#[traversable(client = "Value")]
pub struct AvgBalance {
    /// Reported in BTC.
    pub btc: LazyPerBlock<Bitcoin, State>,
    /// Reported in US dollars: the BTC mean at the spot price.
    pub usd: LazyPerBlock<Dollars, State>,
}

/// Addresses meeting a predicate: receive-based reuse (more than one lifetime receive),
/// spend-based respending (more than one lifetime spend), or exposure.
#[derive(Traversable)]
pub struct ReuseVecs<M: StorageMode = Rw> {
    pub count: FundedTotal<M>,
    /// Balance held at the represented block by funded addresses meeting that
    /// condition.
    #[traversable(lead = leads::SUPPLY_AT_ADDRESSES)]
    pub supply: PredicateSupply<M>,
    pub events: ReuseEvents<M>,
}

#[derive(Traversable)]
#[traversable(choice = choices::SHOWN, opens = funded)]
pub struct FundedTotal<M: StorageMode = Rw> {
    /// Addresses that hold unspent outputs at the represented block and meet
    /// that condition.
    #[traversable(choice = "holding bitcoin")]
    pub funded: StoredCount<State, M>,
    /// Addresses that have ever met that condition, whether or not they hold
    /// unspent outputs at the represented block.
    #[traversable(choice = "ever")]
    pub total: StoredCount<RunningTotal, M>,
}

#[derive(Traversable)]
#[traversable(choice = choices::SHOWN, opens = value)]
pub struct PredicateSupply<M: StorageMode = Rw> {
    #[traversable(flatten)]
    #[traversable(choice = "amount")]
    pub value: Supply<M>,
    /// Their supply as a share of the supply it is part of: all the addresses hold,
    /// unless the series says another.
    #[traversable(lead = "Supply share: how much of a larger group's bitcoin addresses of one kind hold, in percent.")]
    #[traversable(choice = "share")]
    pub share: LazyPercentPerBlock<PartsPerMillion32, State>,
}

#[derive(Traversable)]
pub struct ReuseEvents<M: StorageMode = Rw> {
    /// Received outputs that leave their address meeting that condition: for reuse, every output
    /// after an address's first lifetime output; for respending, outputs to an address that had
    /// already spent more than one output when the receive was applied; for exposure, outputs to
    /// an address exposed when paid, in transaction order (every pay-to-key and Taproot output,
    /// and outputs to a hashed address that has spent, the paying transaction included, so the
    /// change back from its first spend counts). Multiple qualifying outputs to one address
    /// count separately. Shares are of the outputs the addresses received; undefined (null) when
    /// there are none.
    #[traversable(lead = "Payments to a kind of address: the outputs such addresses received.")]
    #[traversable(group = Moved)]
    pub outputs: EventCount<M>,
    /// Inputs spending from an address that met that condition just before the transaction that
    /// spends them, so none of a hashed address's first spend comes from an exposed one. Multiple
    /// qualifying inputs of one address count separately. Shares are of the
    /// inputs the addresses spent; undefined (null) when there are none.
    #[traversable(lead = "Coins spent from a kind of address: the inputs that spent what such addresses held.")]
    #[traversable(group = Moved)]
    pub inputs: EventCount<M>,
    /// Active addresses meeting that condition after their block's events, and their share of
    /// active addresses, each block's added up (an address active in two blocks counts twice in
    /// the share); the share is undefined (null) without active addresses.
    #[traversable(lead = "Active addresses of a kind: how many different addresses of one kind were paid or spent from.")]
    #[traversable(group = Moved)]
    pub active: ActiveEvents<M>,
}

#[derive(Traversable)]
#[traversable(choice = choices::SHOWN)]
pub struct EventCount<M: StorageMode = Rw> {
    #[traversable(lead = "How many there were.")]
    #[traversable(choice = "how many")]
    pub count: PerBlockCumulativeRolling<Count, M>,
    #[traversable(lead = "Their share among all addresses, or all of one type.")]
    #[traversable(choice = "share")]
    pub share: LazyPercentCumulativeRolling<PartsPerMillion32>,
}

#[derive(Traversable)]
#[traversable(client = "EventCount")]
#[traversable(choice = choices::SHOWN)]
pub struct ActiveEvents<M: StorageMode = Rw> {
    #[traversable(lead = "How many there were in the block.")]
    #[traversable(choice = "how many")]
    pub count: AddressCount<M>,
    #[traversable(lead = "The share of active addresses that are of one kind, counted block by block.")]
    #[traversable(choice = "share")]
    pub share: LazyPercentCumulativeRolling<PartsPerMillion32>,
}

impl AddressVecs {
    /// `prefix` is the member's id prefix (`p2pk_`, empty for the root).
    pub fn import(ctx: &ImportContext<'_>, prefix: &str) -> Result<Self> {
        let name = |metric: &str| format!("{prefix}{metric}");
        let count_version = ctx.version + Version::ONE;
        let supply = import_windowed(
            ctx.db,
            &name("address_supply_sats"),
            count_version,
            ctx.mappings,
        )?;
        let outputs = CumulativeSource::import(
            ctx.db,
            &name("address_output_count_cumulative"),
            count_version,
            ctx.mappings,
        )?;
        let inputs = CumulativeSource::import(
            ctx.db,
            &name("address_input_count_cumulative"),
            count_version,
            ctx.mappings,
        )?;
        let funded = CountWithDeltas::import(
            ctx.db,
            &name("funded_address_count"),
            count_version,
            ctx.mappings,
            ctx.windows,
        )?;
        // The total, whose windows are the new addresses, is this count and the funded one.
        let empty_name = name("empty_address_count");
        let empty = import_windowed(ctx.db, &empty_name, count_version, ctx.mappings)?;
        let empty = StoredCount::from_stored(ctx, &empty_name, count_version, empty);
        let total_name = name("total_address_count");
        let total_source = LazyIndexedVec::new(
            &format!("{total_name}_source"),
            count_version,
            &funded.stored,
            &empty.stored,
            |_, funded, empty| funded + empty,
        );
        let total_periods =
            Resolutions::from_source(&total_name, &total_source, count_version, ctx.mappings);
        let total =
            LazyPerBlock::from_resolutions::<Ident>(&total_name, count_version, &total_periods);
        let new = NewAddressCount::new(
            ctx,
            &name("new_address_count"),
            &total_source,
            &total_periods,
        );
        let activity = ActivityVecs::import(ctx, prefix)?;
        let avg_balance =
            AvgBalance::new(ctx, &name("address_balance_avg"), &supply, &funded.stored);
        let reused = ReuseVecs::import(
            ctx,
            prefix,
            "reused",
            &activity,
            &supply,
            outputs.cumulative_source(),
            inputs.cumulative_source(),
        )?;
        let respent = ReuseVecs::import(
            ctx,
            prefix,
            "respent",
            &activity,
            &supply,
            outputs.cumulative_source(),
            inputs.cumulative_source(),
        )?;
        let exposed = ReuseVecs::import(
            ctx,
            prefix,
            "exposed",
            &activity,
            &supply,
            outputs.cumulative_source(),
            inputs.cumulative_source(),
        )?;
        let last_signed = Box::new(Vintage::try_from_fn(|id| {
            PredicateSupply::import(
                ctx,
                &name(&format!("last_signed_{}_exposed_address_supply", 2009 + id.index())),
                &exposed.supply.value.stored,
            )
        })?);
        Ok(Self {
            funded,
            empty,
            total,
            new,
            activity,
            avg_balance,
            reused,
            respent,
            exposed,
            last_signed,
            supply,
            outputs,
            inputs,
        })
    }

    /// Every stored vec by block: the whole days' counts, by day, are written on their own.
    pub fn block_vecs_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.iter_any_stored_mut()
            .filter(|vec| vec.index_type_name() == <Height as PrintableIndex>::to_string())
    }

    #[inline(always)]
    pub fn push(&mut self, state: &MemberState) {
        self.funded.push(Count::from(state.funded));
        self.empty.push(state.empty);
        self.supply.push(state.supply);
        self.outputs.push_block(Count::from(state.outputs));
        self.inputs.push_block(Count::from(state.inputs));
        self.activity.push(&state.activity);
        self.reused.push(&state.reused);
        self.respent.push(&state.respent);
        self.exposed.push(&state.exposed);
        for (year, &value) in self.last_signed.iter_mut().zip(&state.last_signed.0) {
            year.value.push(Sats::from(value));
        }
    }

    /// The running counters at the end of `height`, `None` without that block.
    pub fn restore(&self, height: Height) -> Option<MemberState> {
        let count = |vec: &CachedSeries<Count>| vec.collect_one(height).map(u64::from);
        let supply = |supply: &PredicateSupply| supply.value.stored.collect_one(height);
        let reuse = |vecs: &ReuseVecs| -> Option<ReuseState> {
            Some(ReuseState {
                funded: count(&vecs.count.funded.stored)?,
                total: count(&vecs.count.total.stored)?,
                supply: supply(&vecs.supply)?,
                ..ReuseState::default()
            })
        };
        let mut last_signed = YearSats::default();
        for (slot, year) in last_signed.0.iter_mut().zip(self.last_signed.iter()) {
            *slot = u64::from(supply(year)?);
        }
        Some(MemberState {
            funded: count(&self.funded.stored)?,
            empty: count(&self.empty.stored)?,
            supply: self.supply.collect_one(height)?,
            reused: reuse(&self.reused)?,
            respent: reuse(&self.respent)?,
            exposed: reuse(&self.exposed)?,
            last_signed,
            ..MemberState::default()
        })
    }
}

impl<W: AtLastBlock> StoredCount<W> {
    pub(crate) fn import(ctx: &ImportContext<'_>, name: &str, version: Version) -> Result<Self> {
        let stored = import_cached(ctx.db, name, version, ctx.mappings)?;
        Ok(Self::from_stored(ctx, name, version, stored))
    }

    fn from_stored(
        ctx: &ImportContext<'_>,
        name: &str,
        version: Version,
        stored: CachedSeries<Count>,
    ) -> Self {
        let value = LazyPerBlock::from_height_source::<Ident>(name, version, &stored, ctx.mappings);
        Self { value, stored }
    }

    #[inline(always)]
    pub(crate) fn push(&mut self, count: u64) {
        self.stored.push(Count::from(count));
    }
}

impl NewAddressCount {
    fn new(
        ctx: &ImportContext<'_>,
        name: &str,
        total: &impl ReadableCloneableVec<Height, Count>,
        total_periods: &Resolutions<Count, RunningTotal>,
    ) -> Self {
        Self {
            block: LazyFlow::new(name, ctx.version, total_periods),
            sum: LazyRollingSumsFromHeight::new(
                &format!("{name}_sum"),
                ctx.version,
                total,
                ctx.windows,
                ctx.mappings,
            ),
        }
    }
}

impl AddressCount {
    fn import(ctx: &ImportContext<'_>, name: &str, version: Version, by_day: bool) -> Result<Self> {
        let running_version = version + Version::TWO;
        let running = CumulativeSource::import(
            ctx.db,
            &format!("{name}_cumulative"),
            running_version,
            ctx.mappings,
        )?;
        let source = running.cumulative_source();
        let avg = LazyRollingAvgsFromHeight::new(
            &format!("{name}_avg"),
            running_version,
            source,
            ctx.windows,
            ctx.mappings,
        );
        let block = BlockAndDay {
            height: LazyPreviousDeltaVec::new(name, version, source),
            day1: by_day
                .then(|| DayVec::import(ctx.db, name, version, ctx.open_periods))
                .transpose()?,
        };
        Ok(Self {
            block,
            running,
            avg,
        })
    }
}

impl ActivityVecs {
    fn import(ctx: &ImportContext<'_>, prefix: &str) -> Result<Self> {
        let import = |kind: &str, by_day| {
            AddressCount::import(
                ctx,
                &format!("{prefix}{kind}_address_count"),
                ctx.version + Version::TWO,
                by_day,
            )
        };
        Ok(Self {
            // Whether an address was empty when paid can't be read again from the day's blocks.
            reactivated: import("reactivated", false)?,
            sending: import("sending", true)?,
            receiving: import("receiving", true)?,
            bidirectional: import("bidirectional", true)?,
            active: import("active", true)?,
        })
    }

    /// The day's own counts: sending, receiving, both and either.
    pub fn days_mut(&mut self) -> [&mut DayVec<Count, Whole>; KINDS] {
        [
            &mut self.sending,
            &mut self.receiving,
            &mut self.bidirectional,
            &mut self.active,
        ]
        .map(|count| count.block.day1.as_mut().expect("imported by day"))
    }

    #[inline(always)]
    fn push(&mut self, counts: &BlockActivityCounts) {
        self.reactivated
            .running
            .push_block(Count::from(u64::from(counts.reactivated)));
        self.sending
            .running
            .push_block(Count::from(u64::from(counts.sending)));
        self.receiving
            .running
            .push_block(Count::from(u64::from(counts.receiving)));
        self.bidirectional
            .running
            .push_block(Count::from(u64::from(counts.bidirectional)));
        self.active
            .running
            .push_block(Count::from(u64::from(counts.active())));
    }
}

impl AvgBalance {
    fn new(
        ctx: &ImportContext<'_>,
        name: &str,
        supply: &CachedSeries<Sats>,
        funded: &CachedSeries<Count>,
    ) -> Self {
        let version = ctx.version + Version::TWO;
        let btc = LazyIndexedVec::new(
            &format!("{name}_source"),
            version,
            supply,
            funded,
            // No funded address divides by zero: a non-finite mean, served as null.
            |_, supply, count| {
                Bitcoin::from(f64::from(Bitcoin::from(supply)) / u64::from(count) as f64)
            },
        );
        let usd = LazyIndexedVec::new(
            &format!("{name}_usd_source"),
            version,
            &btc,
            ctx.spot,
            |_, btc, spot| Dollars::from(f64::from(btc) * f64::from(Dollars::from(spot))),
        );
        Self {
            btc: LazyPerBlock::from_height_source::<Ident>(name, version, &btc, ctx.mappings),
            usd: LazyPerBlock::from_height_source::<Ident>(
                &format!("{name}_usd"),
                version,
                &usd,
                ctx.mappings,
            ),
        }
    }
}

impl ReuseVecs {
    fn import(
        ctx: &ImportContext<'_>,
        prefix: &str,
        predicate: &str,
        activity: &ActivityVecs,
        address_supply: &CachedSeries<Sats>,
        outputs: &impl ReadableCloneableVec<Height, Count>,
        inputs: &impl ReadableCloneableVec<Height, Count>,
    ) -> Result<Self> {
        let name = |metric: &str| format!("{prefix}{metric}");
        let count = |metric: &str| {
            PerBlockCumulativeRolling::import(
                ctx.db,
                &name(&format!("{metric}_count")),
                ctx.version + Version::ONE,
                ctx.mappings,
                ctx.windows,
            )
        };
        let output_metric = format!("output_to_{predicate}_address");
        let output_count = count(&output_metric)?;
        let output_share = event_share(
            ctx,
            &name(&format!("{output_metric}_share")),
            output_count.cumulative_source(),
            outputs,
        );
        let input_metric = format!("input_from_{predicate}_address");
        let input_count = count(&input_metric)?;
        let input_share = event_share(
            ctx,
            &name(&format!("{input_metric}_share")),
            input_count.cumulative_source(),
            inputs,
        );
        let active_count = AddressCount::import(
            ctx,
            &name(&format!("active_{predicate}_address_count")),
            ctx.version,
            false,
        )?;
        let active_share = event_share(
            ctx,
            &name(&format!("active_{predicate}_address_share")),
            active_count.running.cumulative_source(),
            activity.active.running.cumulative_source(),
        );
        Ok(Self {
            count: FundedTotal::import(ctx, prefix, predicate)?,
            supply: PredicateSupply::import(
                ctx,
                &name(&format!("{predicate}_address_supply")),
                address_supply,
            )?,
            events: ReuseEvents {
                outputs: EventCount {
                    count: output_count,
                    share: output_share,
                },
                inputs: EventCount {
                    count: input_count,
                    share: input_share,
                },
                active: ActiveEvents {
                    count: active_count,
                    share: active_share,
                },
            },
        })
    }

    #[inline(always)]
    fn push(&mut self, state: &ReuseState) {
        self.count.push(state.funded, state.total);
        self.supply.value.push(state.supply);
        let events = &mut self.events;
        events
            .outputs
            .count
            .push_block(Count::from(state.output_events));
        events
            .inputs
            .count
            .push_block(Count::from(state.input_events));
        events.active.count.running.push_block(Count::from(state.active));
    }
}

impl FundedTotal {
    fn import(ctx: &ImportContext<'_>, prefix: &str, predicate: &str) -> Result<Self> {
        let version = ctx.version + Version::ONE;
        Ok(Self {
            funded: StoredCount::import(
                ctx,
                &format!("{prefix}funded_{predicate}_address_count"),
                version,
            )?,
            total: StoredCount::import(
                ctx,
                &format!("{prefix}total_{predicate}_address_count"),
                version,
            )?,
        })
    }

    #[inline(always)]
    fn push(&mut self, funded: u64, total: u64) {
        self.funded.push(funded);
        self.total.push(total);
    }
}

impl PredicateSupply {
    /// `address_supply` is the supply the predicate is a part of, the share's denominator.
    pub fn import(
        ctx: &ImportContext<'_>,
        name: &str,
        address_supply: &CachedSeries<Sats>,
    ) -> Result<Self> {
        let version = ctx.version + Version::ONE;
        let value = Supply::import(ctx.db, name, version, ctx.mappings, ctx.spot)?;
        let share_name = format!("{name}_share");
        let source = LazyIndexedVec::new(
            &format!("{share_name}_ppm"),
            version,
            &value.stored,
            address_supply,
            |_, part, total| Quotient::<PartsPerMillion32>::apply(part, total),
        );
        let share =
            LazyPercentPerBlock::from_height_source(&share_name, version, &source, ctx.mappings);
        Ok(Self { value, share })
    }
}

/// A cumulative or windowed share of two cumulative counts.
fn event_share(
    ctx: &ImportContext<'_>,
    name: &str,
    numerator: &impl ReadableCloneableVec<Height, Count>,
    denominator: &impl ReadableCloneableVec<Height, Count>,
) -> LazyPercentCumulativeRolling<PartsPerMillion32> {
    LazyPercentCumulativeRolling::from_cumulative_ratio::<Count, Count, Quotient<PartsPerMillion32>>(
        name,
        ctx.version,
        numerator,
        denominator,
        ctx.windows,
        ctx.mappings,
    )
}
