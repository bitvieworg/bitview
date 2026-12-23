use bitview_compute::{ComputeRollingStats, ComputedVecValue};
use bitview_primitives::PartsPerMillionSigned32;
use bitview_traversable::{State, Traversable};
use bitview_vecs::{PerBlock, PercentPerBlock, ops::RelativeChange};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::Height;
use schemars::JsonSchema;
use vecdb::{ComputeVec, Rw, StorageMode};

#[derive(Traversable)]
pub struct HashPriceValueVecs<T, M: StorageMode = Rw>
where
    T: ComputedVecValue + JsonSchema,
{
    /// Per PH/s of hash rate per day, where one PH/s is 10^15 hashes per second.
    #[traversable(window = Days(1))]
    pub value: PerBlock<T, State, M>,
    /// Running all-time low of the per-PH/s series, skipping zero and null values;
    /// null until the first positive value exists.
    #[traversable(lead = "All-time low: the least a unit of computing power has earned miners in a day so far.")]
    pub atl: PerBlock<T, State, M>,
    /// Per-PH/s value at the represented block divided by its running all-time
    /// low, minus one. Zero marks the historical floor and positive values
    /// measure the rebound above it. Undefined (null) before a nonzero low exists.
    #[traversable(lead = "Rise from the all-time low: what a unit of computing power earns in a day, in percent above the least so far.")]
    pub rebound: PercentPerBlock<PartsPerMillionSigned32, State, M>,
}

impl<T> HashPriceValueVecs<T>
where
    T: ComputedVecValue + JsonSchema + Ord + Default + Into<f64>,
{
    pub(crate) fn compute_floor_and_rebound(
        &mut self,
        max_from: Height,
        exit: &Exit,
    ) -> Result<()> {
        self.atl
            .height
            .compute_all_time_low::<T>(max_from, &self.value.height, exit)?;
        self.rebound
            .fixed
            .height
            .compute_binary::<T, T, RelativeChange<PartsPerMillionSigned32>>(
                max_from,
                &self.value.height,
                &self.atl.height,
                exit,
            )?;
        Ok(())
    }
}
