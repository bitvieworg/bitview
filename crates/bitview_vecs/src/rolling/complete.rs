use bitview_compute::{NumericValue, Quantity};
use bitview_traversable::Traversable;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Height, Version};
use schemars::JsonSchema;
use vecdb::{Database, ReadableCloneableVec, ReadableVec, Rw, StorageMode, VecValue};

use crate::{
    IndexSources, LazyRollingAvgsFromHeight, LazyRollingSumsFromHeight, RollingDistribution,
    WindowStarts, shapes::Windows,
};

/// Lazy rolling sums and averages with stored rolling distribution statistics. Sums and
/// statistics are in `T::Sum`, averages in its `Quantity::Fract`.
#[derive(Traversable)]
pub struct RollingComplete<T, M: StorageMode = Rw>
where
    T: NumericValue + JsonSchema + Quantity,
{
    pub sum: LazyRollingSumsFromHeight<T::Sum>,
    pub(crate) avg: LazyRollingAvgsFromHeight<T::Sum>,
    #[traversable(flatten)]
    pub(crate) distribution: RollingDistribution<T::Sum, M>,
}

impl<T> RollingComplete<T>
where
    T: NumericValue + JsonSchema + Quantity,
{
    pub(crate) fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        cumulative: &impl ReadableCloneableVec<Height, T::Sum>,
        window_starts: &Windows<&impl ReadableCloneableVec<Height, Height>>,
    ) -> Result<Self> {
        Ok(Self {
            sum: LazyRollingSumsFromHeight::new(
                &format!("{name}_sum"),
                version,
                cumulative,
                window_starts,
                indexes,
            ),
            avg: LazyRollingAvgsFromHeight::new(
                &format!("{name}_avg"),
                version,
                cumulative,
                window_starts,
                indexes,
            ),
            distribution: RollingDistribution::import(db, name, version + Version::ONE, indexes)?,
        })
    }

    pub(crate) fn compute<S>(
        &mut self,
        max_from: Height,
        windows: &WindowStarts<'_>,
        source: &impl ReadableVec<Height, S>,
        exit: &Exit,
    ) -> Result<()>
    where
        T::Sum: From<f64> + Default + Copy + Ord,
        S: VecValue + Copy,
        f64: From<S>,
    {
        self.distribution
            .compute_distribution(max_from, windows, source, exit)
    }
}
