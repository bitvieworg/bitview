use bitview_compute::{prepare_days, write_locked};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Day1, Dollars, Height, Percent, PlanStep, Version};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{DayVec, OpenPeriods};
use vecdb::{AnyStoredVec, Database, ReadableVec, Rw, StorageMode};

use super::LossPercentileId;

/// The floors the plan buys on, the highest first, and the percent of the savings it spends on
/// each.
pub(crate) const FLOORS: [(LossPercentileId, f64); 5] = [
    (LossPercentileId::P95, 10.0),
    (LossPercentileId::P98, 20.0),
    (LossPercentileId::P99, 40.0),
    (LossPercentileId::P99_5, 80.0),
    (LossPercentileId::P99_9, 100.0),
];

/// The smart plan of bitview.space/stack, day by day: from each all-time high save and buy nothing,
/// buy on Bedrock's mobile supply floors, put in what's left once the price closes above what young
/// coins cost, then buy each saving as it comes. It reads each day's close (UTC) and the days before
/// it alone; the open day's moves with its blocks. A visitor's amounts and dates are the page's.
#[derive(Traversable)]
pub struct Plan<M: StorageMode = Rw> {
    /// The step of the smart plan on the Stack page (bitview.space/stack), by the day's close (UTC):
    /// 0 waiting, 1 on the floors, 2 all in, 3 keep buying. A close above every close before it goes
    /// back to waiting. A close at or under Bedrock's highest mobile supply floor
    /// (`bedrock_mobile_supply_floor_p95`) starts the floors. From there, the first close above both
    /// `age_under_6m_mobile_capitalized_price` and `age_under_6m_mobile_median_capitalized_price`,
    /// what coins younger than six months cost, is all in, for that day alone; the days after it keep
    /// buying. Null before 28 November 2012, when Bedrock's floors begin. One fixed rule, chosen with hindsight and followed
    /// day by day; not advice.
    #[traversable(lead = "Smart plan, the step of the Stack page's fixed buying rule (chosen with hindsight, not advice): 0 waiting, 1 watching Bedrock's floors (prices where holders' losses would be extreme), 2 all savings spent that day, 3 each new saving spent.")]
    step: M::Stored<DayVec<PlanStep, State>>,
    /// The percent of the money saved so far that the smart plan on the Stack page
    /// (bitview.space/stack) spends at the day's close (UTC). While waiting, 0. On the floors, by the
    /// lowest of Bedrock's mobile supply floors the close is at or under: 10 at the 95% floor, 20 at
    /// the 98%, 40 at the 99%, 80 at the 99.5%, 100 at the 99.9%, and 0 above them all. All in and
    /// after it, 100: each saving as it comes. Null before 28 November 2012, when Bedrock's floors
    /// begin. One fixed rule, chosen with hindsight and followed
    /// day by day; not advice.
    #[traversable(lead = "Smart plan, the part to spend: the percent of the money saved that the Stack page's fixed buying rule (chosen with hindsight, not advice) spends that day.")]
    spend_share: M::Stored<DayVec<Percent, State>>,
    /// The highest price at the end of any day so far (UTC, a day's last block). `price_ath` also
    /// counts the prices within a day, so it is this or more. Null before the first exchange price
    /// (August 2010).
    #[traversable(lead = "Record close: the highest price a day has ended at, so far.")]
    #[traversable(group = Extremes, unit = "A price in US dollars per bitcoin.", statistic = Said("The highest daily close yet"))]
    close_ath: M::Stored<DayVec<Dollars, State>>,
}

impl Plan {
    pub(crate) fn import(db: &Database, version: Version, open_days: &OpenPeriods) -> Result<Self> {
        Ok(Self {
            step: DayVec::import(db, "bedrock_plan_step", version, open_days)?,
            spend_share: DayVec::import(db, "bedrock_plan_spend_share", version, open_days)?,
            close_ath: DayVec::import(db, "price_close_ath", version, open_days)?,
        })
    }

    /// Writes the days from the one before block `from`'s on, each from the row before it. `floors`
    /// are those of [`FLOORS`], `young` the average and the median price of coins younger than six
    /// months.
    pub(crate) fn compute<L: ReadableVec<Day1, Option<Dollars>>>(
        &mut self,
        from: Height,
        day_of_height: &impl ReadableVec<Height, Day1>,
        close: &impl ReadableVec<Day1, Option<Dollars>>,
        floors: [&L; FLOORS.len()],
        young: [&L; 2],
        exit: &Exit,
    ) -> Result<()> {
        let lines = || floors.iter().chain(&young);
        let end = lines().map(|line| line.len()).fold(close.len(), usize::min);
        let version = Version::ONE
            + day_of_height.version()
            + close.version()
            + lines().map(|line| line.version()).sum::<Version>();
        let start = prepare_days(self.outputs(), version, day_of_height, from, end, exit)?;
        let before = start.checked_sub(1);
        let mut step = before
            .and_then(|day| self.step.collect_one_at(day))
            .unwrap_or(PlanStep::NAN);
        // (0 before the first price, which NaN is stored for.)
        let mut highest = before
            .and_then(|day| self.close_ath.collect_one_at(day))
            .map_or(0.0, |high| f64::from(high).max(0.0));

        let closes = close.collect_range_at(start, end);
        let floors = floors.map(|line| line.collect_range_at(start, end));
        let young = young.map(|line| line.collect_range_at(start, end));
        for (at, day) in (start..end).enumerate() {
            let price = |line: &Vec<Option<Dollars>>| line[at].map_or(f64::NAN, f64::from);
            let close = price(&closes);
            let floors = floors.each_ref().map(price);
            let young = young.each_ref().map(price);
            let record = close > highest;
            highest = highest.max(close);

            let begun = floors.iter().chain(&young).all(|level| *level > 0.0);
            step = if begun { next_step(step, record, close, floors[0], young) } else { PlanStep::NAN };
            let open = day + 1 == end;
            self.step.push_period(step, open);
            self.spend_share.push_period(Percent::from(spend_share(step, close, floors)), open);
            self.close_ath
                .push_period(if highest > 0.0 { Dollars::from(highest) } else { Dollars::NAN }, open);
        }
        write_locked(self.outputs(), exit)
    }

    fn outputs(&mut self) -> [&mut dyn AnyStoredVec; 3] {
        [
            &mut self.step,
            &mut self.spend_share,
            &mut self.close_ath,
        ]
    }
}

/// A day's step, from the day `before`'s: undefined there is waiting, as from a first high.
fn next_step(
    before: PlanStep,
    record: bool,
    close: f64,
    first_floor: f64,
    [average, median]: [f64; 2],
) -> PlanStep {
    match before {
        _ if record => PlanStep::WAITING,
        PlanStep::ALL_IN | PlanStep::KEEP_BUYING => PlanStep::KEEP_BUYING,
        _ if before != PlanStep::ON_THE_FLOORS && close > first_floor => PlanStep::WAITING,
        _ if close > average.max(median) => PlanStep::ALL_IN,
        _ => PlanStep::ON_THE_FLOORS,
    }
}

/// The percent of the savings a day spends.
fn spend_share(step: PlanStep, close: f64, floors: [f64; FLOORS.len()]) -> f64 {
    match step {
        PlanStep::WAITING => 0.0,
        PlanStep::ON_THE_FLOORS => floors
            .iter()
            .zip(FLOORS)
            .rfind(|&(&floor, _)| close <= floor)
            .map_or(0.0, |(_, (_, percent))| percent),
        PlanStep::ALL_IN | PlanStep::KEEP_BUYING => 100.0,
        _ => f64::NAN,
    }
}
