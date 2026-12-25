use bitview_primitives::choices;
use std::ops::Range;

use bitview_compute::NumericValue;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Day1, Height, Month1, TxIndex, VSize, Version, Week1, Year1};
use bitview_traversable::{Traversable, Whole};
use bitview_vecs::{
    BlockSeries, IndexSources, Open, OpenPeriods, PeriodVec, compute_whole,
};
use schemars::JsonSchema;
use vecdb::{
    Database, ImportableVec, Pco, PcoVec, PcoVecValue, ReadableVec, Rw, StorageMode, VecIndex,
};

use super::{Kind, Tally};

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
    open: M::WriteOnly<[Open<Tally<T, K>>; 4]>,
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
    /// Adds every value of `blocks` to `tally`.
    fn gather<T, K>(&self, tally: &mut Tally<T, K>, blocks: Range<usize>)
    where
        T: PcoVecValue + Pco<NumberType = u64>,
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
                        tally.add(value, u64::from(vsize));
                    }
                } else {
                    for &value in &values[txs] {
                        tally.add(value, 1);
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

    /// Each period's percentiles, from the first that `blocks`, those new in this update, reach:
    /// each counts every value for itself, so none depends on another's.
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
        let version = rows.first_tx.version()
            + rows.values.version()
            + rows.vsizes.map_or(Version::ZERO, |vsizes| vsizes.version());
        let Self {
            p10,
            p25,
            median,
            p75,
            p90,
            open: [day1, week1, month1, year1],
        } = self;
        let mut percentiles = [p10, p25, median, p75, p90];
        macro_rules! periods {
            ($($period:ident)*) => {
                $(compute_whole(
                    percentiles.each_mut().map(|percentile| &mut percentile.$period),
                    $period,
                    version,
                    &indexes.first_height.$period,
                    blocks.clone(),
                    |tally, blocks| {
                        rows.gather(tally, blocks);
                        Ok(())
                    },
                    exit,
                )?;)*
            };
        }
        periods!(day1 week1 month1 year1);
        Ok(())
    }
}
