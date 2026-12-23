use bitview_error::Result;
use bitview_plugin_blocks::DifficultyVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{
    Accumulation, Day1, Day3, DifficultyEpoch, HalvingEpoch, Hashrate, Height, Hour1, Hour4,
    Hour12, Minute10, Minute30, Month1, Month3, Month6, TARGET_BLOCKS_PER_DAY_F64, Timestamp,
    Version, Week1, Year1, Year10,
};
use bitview_traversable::{Blocks, PeriodRule, PeriodWord, State, Traversable};
use bitview_vecs::{
    AggResolutions, AsOf, CachedSeries, LazyAggVec, LazyIndexedVec, PerDay, Resolutions,
    import_cached, shapes::PerResolution,
};
use vecdb::{Database, ReadableCloneableVec, Rw, StorageMode};

/// How blocks make a period of the network's hash rate.
#[derive(Clone, Copy, Debug)]
pub struct WorkOverTime;

impl PeriodWord for WorkOverTime {
    const RULE: PeriodRule = PeriodRule {
        accumulation: Accumulation::Level,
        blocks: Blocks::All,
        sentence: "By period up to a day, the 24 hours before the period's last block. By longer period or epoch, the whole period: from the last block before it to its last one, or those 24 hours while it is younger than a day.",
    };
}

type LastDay<I> = LazyAggVec<I, Option<Hashrate>, Height, Hashrate, AsOf<State>>;
/// The whole period's rate, or the last day's where it has none.
type Whole<I, T> =
    LazyIndexedVec<I, Option<Hashrate>, T, T, fn(I, Option<Hashrate>, T) -> T>;
type Period<I> = Whole<I, Option<Hashrate>>;

type Periods = PerResolution<
    LastDay<Minute10>,
    LastDay<Minute30>,
    LastDay<Hour1>,
    LastDay<Hour4>,
    LastDay<Hour12>,
    LastDay<Day1>,
    Period<Day3>,
    Period<Week1>,
    Period<Month1>,
    Period<Month3>,
    Period<Month6>,
    Period<Year1>,
    Period<Year10>,
    Whole<HalvingEpoch, Hashrate>,
    Whole<DifficultyEpoch, Hashrate>,
>;

/// The network's hash rate over the 24 hours to each block, and over each longer period.
#[derive(Traversable)]
#[traversable(merge)]
pub struct NetworkRate<M: StorageMode = Rw> {
    #[traversable(period = WorkOverTime)]
    pub height: CachedSeries<Hashrate, M>,
    #[traversable(flatten, period = WorkOverTime)]
    pub periods: Box<Periods>,
}

impl NetworkRate {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        mappings: &MappingsVecs,
        difficulty: &DifficultyVecs,
    ) -> Result<Self> {
        let height = import_cached(db, name, version, mappings)?;
        // Each block's share of a day's work at the ten-minute target.
        let work = LazyIndexedVec::new(
            "hashrate_daily_share",
            version,
            &difficulty.hashrate.height,
            &mappings.timestamp.monotonic,
            |_: Height, rate: Hashrate, time: Timestamp| {
                (f64::from(rate) / TARGET_BLOCKS_PER_DAY_F64, time)
            },
        );
        let whole = AggResolutions::<Option<Hashrate>, _, PerDay>::aggregate(
            name,
            version,
            &work.read_only_boxed_clone(),
            mappings,
        );
        let day = Resolutions::<_, State>::from_source(name, &height, version, mappings).0;
        let version = version + Version::ONE;
        macro_rules! periods {
            ($($to_a_day:ident)*; $($longer:ident)*; $($epoch:ident)*) => {
                PerResolution {
                    $($to_a_day: day.$to_a_day,)*
                    $($longer: LazyIndexedVec::new(
                        name, version, &whole.$longer, &day.$longer, |_, whole, day| whole.or(day),
                    ),)*
                    $($epoch: LazyIndexedVec::new(
                        name, version, &whole.$epoch, &day.$epoch, |_, whole, day| whole.unwrap_or(day),
                    ),)*
                }
            };
        }
        Ok(Self {
            periods: Box::new(periods!(
                minute10 minute30 hour1 hour4 hour12 day1;
                day3 week1 month1 month3 month6 year1 year10;
                halving_epoch difficulty_epoch
            )),
            height,
        })
    }
}
