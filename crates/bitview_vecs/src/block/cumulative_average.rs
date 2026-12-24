use bitview_compute::{NumericValue, Quantity};
use bitview_traversable::{Highest, Traversable};
use bitview_error::Result;
use bitview_primitives::{Height, Version, choices};
use derive_more::{Deref, DerefMut};
use schemars::JsonSchema;
use vecdb::{Convert, Database, LazyVec, ReadableCloneableVec, Rw, StorageMode};

use crate::{
    AggResolutions, Among, IndexSources, LazyPreviousDeltaVec, LazyRollingAvgsFromHeight,
    LazyRollingSumsFromHeight, PerBlockCumulative, shapes::Windows,
};

/// A stored running total with lazy exact per-block values, window sums and window averages, and
/// the highest of each period's blocks, for a quantity whose total over a period says nothing (a
/// day's block intervals add up to the day): the per-block value is by block only.
#[derive(Deref, DerefMut, Traversable)]
#[traversable(client = "Averaged", choice = choices::SHOWN)]
pub struct PerBlockCumulativeAverage<T, M: StorageMode = Rw>
where
    T: NumericValue + JsonSchema + Quantity<Sum = T>,
{
    #[traversable(accumulation = Flow, choice = "each one")]
    block: LazyPreviousDeltaVec<Height, T>,
    #[deref]
    #[deref_mut]
    #[traversable(flatten, choice = "added up")]
    running: PerBlockCumulative<T, M>,
    /// Exact total over each trailing window, from the same source as the averages.
    #[traversable(choice = "added up")]
    sum: LazyRollingSumsFromHeight<T>,
    avg: LazyRollingAvgsFromHeight<T>,
    // Worked out from the per-block values when asked. (Not a doc comment: it would be served
    // as the series' description.)
    #[traversable(period = Highest, choice = "highest")]
    max: Box<AggResolutions<Option<T>, Option<T>, Among<Highest>>>,
}

impl<T> PerBlockCumulativeAverage<T>
where
    T: NumericValue + JsonSchema + Quantity<Sum = T>,
{
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&impl ReadableCloneableVec<Height, Height>>,
    ) -> Result<Self> {
        // The running total and its windows are two versions above the per-block value: both
        // numbers are the stored ones, so no series' version moves.
        let cumulative_version = version + Version::TWO;
        let running = PerBlockCumulative::import(db, name, cumulative_version, indexes)?;
        let source = running.cumulative_source();
        let block = LazyPreviousDeltaVec::new(name, version, source);
        let sum = LazyRollingSumsFromHeight::new(
            &format!("{name}_sum"),
            cumulative_version,
            source,
            window_starts,
            indexes,
        );
        let avg = LazyRollingAvgsFromHeight::new(
            &format!("{name}_avg"),
            cumulative_version,
            source,
            window_starts,
            indexes,
        );
        // Every block has a value: `Among` reads them as optional ones.
        let values =
            LazyVec::<Height, Option<T>, T>::transformed::<Convert>(name, version, block.read_only_boxed_clone());
        let max = Box::new(AggResolutions::aggregate(
            &format!("{name}_max"),
            version,
            &values.read_only_boxed_clone(),
            indexes,
        ));

        Ok(Self {
            block,
            running,
            sum,
            avg,
            max,
        })
    }
}
