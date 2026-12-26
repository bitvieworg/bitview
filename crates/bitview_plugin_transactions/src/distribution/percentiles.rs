use bitview_primitives::choices;
use std::ops::Range;

use bitview_compute::{NumericValue, prepare_computed, write_locked};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Day1, Height, Month1, TxIndex, VSize, Version, Week1, Year1};
use bitview_traversable::{Traversable, Whole};
use bitview_vecs::{BlockSeries, IndexSources, OpenPeriods, PeriodVec, RangeMapVec};
use schemars::JsonSchema;
use vecdb::{
    AnyStoredVec, AnyVec, Database, ImportableVec, Pco, PcoVec, PcoVecValue, ReadableVec, Rw, StorageMode, VecIndex,
};

use super::{Kind, PeriodTallies};

/// Blocks whose transactions are read at once.
const READ_BLOCKS: usize = 64;
/// Bump when a period's ranks change.
const VERSION: Version = Version::ONE;

/// One percentile: each block's, and the exact one of every transaction of a day, week, month and
/// year.
#[derive(Traversable)]
#[traversable(merge)]
pub struct Percentile<T, M: StorageMode = Rw>
where
    T: PcoVecValue + JsonSchema,
{
    #[traversable(period = Whole)]
    pub height: BlockSeries<T, M>,
    day1: M::Stored<PeriodVec<Day1, T, Whole>>,
    week1: M::Stored<PeriodVec<Week1, T, Whole>>,
    month1: M::Stored<PeriodVec<Month1, T, Whole>>,
    year1: M::Stored<PeriodVec<Year1, T, Whole>>,
}

/// The percentiles of a per-transaction value, ids `{name}_{percentile}`.
#[derive(Traversable)]
#[traversable(choice = choices::FIGURE)]
pub struct Percentiles<T, K, M: StorageMode = Rw>
where
    T: PcoVecValue + JsonSchema,
    K: Kind,
{
    #[traversable(lead = K::LEADS.p10)]
    #[traversable(choice = "10% at or below")]
    pub p10: Percentile<T, M>,
    #[traversable(lead = K::LEADS.p25)]
    #[traversable(choice = "25% at or below")]
    pub p25: Percentile<T, M>,
    #[traversable(lead = K::LEADS.median)]
    #[traversable(choice = "median")]
    pub median: Percentile<T, M>,
    #[traversable(lead = K::LEADS.p75)]
    #[traversable(choice = "75% at or below")]
    pub p75: Percentile<T, M>,
    #[traversable(lead = K::LEADS.p90)]
    #[traversable(choice = "90% at or below")]
    pub p90: Percentile<T, M>,
    /// The values of the day, week, month and year open at the tip.
    open: M::WriteOnly<PeriodTallies<T, K>>,
}

impl<T: PcoVecValue + JsonSchema> Percentile<T> {
    fn import(
        db: &Database,
        name: &str,
        version: Version,
        book: &OpenPeriods,
    ) -> Result<Self> {
        let periods = version + VERSION;
        Ok(Self {
            height: PcoVec::import(db, name, version)?,
            day1: PeriodVec::import(db, name, periods, book)?,
            week1: PeriodVec::import(db, name, periods, book)?,
            month1: PeriodVec::import(db, name, periods, book)?,
            year1: PeriodVec::import(db, name, periods, book)?,
        })
    }

    fn periods_mut(&mut self) -> [&mut dyn AnyStoredVec; 4] {
        [&mut self.day1, &mut self.week1, &mut self.month1, &mut self.year1]
    }
}

/// Cuts `outputs` back to the first period that `blocks`, those new or changed in this update, reach, or that isn't
/// stored: the blocks of each from there on, the last being open.
fn left<I: VecIndex, T: PcoVecValue>(
    outputs: [&mut PeriodVec<I, T, Whole>; 5],
    first_height: &RangeMapVec<I, Height>,
    version: Version,
    blocks: &Range<usize>,
    exit: &Exit,
) -> Result<Vec<Range<usize>>> {
    let periods = first_height.load();
    // The period of the last unchanged block: a replaced block can have been in it.
    let first = prepare_computed(
        outputs,
        version + first_height.version(),
        periods.reached(blocks.start).saturating_sub(1),
        exit,
    )?;
    Ok((first..periods.reached(blocks.end))
        .map(|period| periods.range(period, blocks.end))
        .collect())
}

/// Pushes the next periods' percentiles, all closed, or the `open` one's.
fn push<I: VecIndex, T: PcoVecValue>(
    mut outputs: [&mut PeriodVec<I, T, Whole>; 5],
    periods: impl IntoIterator<Item = [T; 5]>,
    open: bool,
) {
    for values in periods {
        for (output, value) in outputs.iter_mut().zip(values) {
            output.push_period(value, open);
        }
    }
}

/// Where a value is, by transaction, and what each transaction counts for.
pub struct Rows<'a, V, F> {
    pub first_tx: &'a F,
    pub values: &'a V,
    /// A transaction counts for its vbytes; without, for one.
    pub vsizes: Option<&'a dyn ReadableVec<TxIndex, VSize>>,
    /// Each block's first transactions, left out: its coinbase, or none.
    pub skipped: usize,
}

impl<V, F> Rows<'_, V, F> {
    /// Gives `each` every value of `blocks`, with what it counts for.
    pub fn each<T>(&self, blocks: Range<usize>, mut each: impl FnMut(T, u64))
    where
        T: PcoVecValue,
        V: ReadableVec<TxIndex, T>,
        F: ReadableVec<Height, TxIndex>,
    {
        let (mut values, mut vsizes) = (Vec::new(), Vec::new());
        for from in blocks.clone().step_by(READ_BLOCKS) {
            let to = blocks.end.min(from + READ_BLOCKS);
            let mut bounds = self.first_tx.collect_range_at(from, to + 1);
            if bounds.len() == to - from {
                bounds.push(TxIndex::from(self.values.len()));
            }
            let (first, end) = (bounds[0].to_usize(), bounds[to - from].to_usize());
            values.clear();
            self.values.read_uncached_into_at(first, end, &mut values);
            if let Some(source) = self.vsizes {
                vsizes.clear();
                source.read_uncached_into_at(first, end, &mut vsizes);
            }
            for block in bounds.windows(2) {
                let txs = block[0].to_usize() - first + self.skipped..block[1].to_usize() - first;
                if self.vsizes.is_some() {
                    for (&value, &vsize) in values[txs.clone()].iter().zip(&vsizes[txs]) {
                        each(value, u64::from(vsize));
                    }
                } else {
                    for &value in &values[txs] {
                        each(value, 1);
                    }
                }
            }
        }
    }
}

impl<T, K> Percentiles<T, K>
where
    T: NumericValue + JsonSchema + Pco<NumberType = u64>,
    K: Kind,
{
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        book: &OpenPeriods,
    ) -> Result<Self> {
        let percentile =
            |suffix| Percentile::import(db, &format!("{name}_{suffix}"), version, book);
        Ok(Self {
            p10: percentile("p10")?,
            p25: percentile("p25")?,
            median: percentile("median")?,
            p75: percentile("p75")?,
            p90: percentile("p90")?,
            open: Default::default(),
        })
    }

    pub fn heights_mut(&mut self) -> impl Iterator<Item = &mut BlockSeries<T>> {
        [
            &mut self.p10.height,
            &mut self.p25.height,
            &mut self.median.height,
            &mut self.p75.height,
            &mut self.p90.height,
        ]
        .into_iter()
    }

    /// Each period's percentiles, from the first that `blocks`, those new in this update, reach.
    pub fn compute_periods<V, F>(
        &mut self,
        rows: &Rows<'_, V, F>,
        indexes: &IndexSources,
        blocks: &Range<usize>,
        exit: &Exit,
    ) -> Result<()>
    where
        V: ReadableVec<TxIndex, T>,
        F: ReadableVec<Height, TxIndex>,
    {
        if blocks.end == 0 {
            return Ok(());
        }
        let version = rows.first_tx.version()
            + rows.values.version()
            + rows.vsizes.map_or(Version::ZERO, |vsizes| vsizes.version());
        let first_height = &indexes.first_height;
        let Self { p10, p25, median, p75, p90, open } = self;
        let mut percentiles = [p10, p25, median, p75, p90];
        macro_rules! of {
            ($period:ident) => {
                percentiles.each_mut().map(|percentile| &mut percentile.$period)
            };
        }
        let left = [
            left(of!(day1), &first_height.day1, version, blocks, exit)?,
            left(of!(week1), &first_height.week1, version, blocks, exit)?,
            left(of!(month1), &first_height.month1, version, blocks, exit)?,
            left(of!(year1), &first_height.year1, version, blocks, exit)?,
        ];
        let [day, week, month, year] =
            open.count(&left, blocks.start, &first_height.day1, rows, |[days, weeks, months, years]| {
                push(of!(day1), days.drain(..), false);
                push(of!(week1), weeks.drain(..), false);
                push(of!(month1), months.drain(..), false);
                push(of!(year1), years.drain(..), false);
                write_locked(percentiles.iter_mut().flat_map(|percentile| percentile.periods_mut()), exit)
            })?;
        push(of!(day1), [day], true);
        push(of!(week1), [week], true);
        push(of!(month1), [month], true);
        push(of!(year1), [year], true);
        Ok(())
    }
}
