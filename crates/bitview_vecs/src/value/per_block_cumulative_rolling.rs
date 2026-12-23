use bitview_traversable::{RunningTotal, Traversable};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{
    ComputeVec, Database, ReadableCloneableVec, ReadableVec, Rw, StorageMode, VecValue,
};

use crate::{
    CumulativeState, IndexSources, LazyRollingSumsAmountFromHeight, LazyValueBlock, ValuePerBlock,
    shapes::Windows,
};

#[derive(Traversable)]
#[traversable(client = "ValueFlow")]
pub struct ValuePerBlockCumulativeRolling<M: StorageMode = Rw> {
    /// Value for the represented block.
    pub block: LazyValueBlock,
    /// Cumulative value through the represented block.
    pub cumulative: ValuePerBlock<RunningTotal, M>,
    pub sum: LazyRollingSumsAmountFromHeight,
    last_sats: M::WriteOnly<CumulativeState<Sats>>,
    last_cents: M::WriteOnly<CumulativeState<Cents>>,
}

/// Of the sums, and once more of the block and running total they are read from.
const VERSION: Version = Version::TWO;

impl ValuePerBlockCumulativeRolling {
    pub fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&impl ReadableCloneableVec<Height, Height>>,
    ) -> Result<Self> {
        let sum_version = version + VERSION;
        let version = sum_version + VERSION;
        let cumulative = ValuePerBlock::import(db, &format!("{name}_cumulative"), version, indexes)?;
        let (sats, cents) = (&cumulative.sats.resolutions, &cumulative.cents.resolutions);
        Ok(Self {
            block: LazyValueBlock::from_cumulative(name, version, sats, cents),
            sum: LazyRollingSumsAmountFromHeight::new(
                &format!("{name}_sum"),
                sum_version,
                sats.height_source(),
                cents.height_source(),
                window_starts,
                indexes,
            ),
            cumulative,
            last_sats: Default::default(),
            last_cents: Default::default(),
        })
    }

    /// Appends one block's sats; fiat values compute apart.
    pub fn push_sats(&mut self, value: Sats) {
        self.last_sats.push(&mut self.cumulative.sats.height, value);
    }

    pub fn compute_from<S>(
        &mut self,
        max_from: Height,
        price_cents: &impl ReadableVec<Height, Cents>,
        source: &impl ReadableVec<Height, S>,
        mut transform: impl FnMut(Height, S) -> Sats,
        exit: &Exit,
    ) -> Result<()>
    where
        S: VecValue,
    {
        let last = &mut self.last_sats;
        self.cumulative.sats.height.compute_transform(
            max_from,
            source,
            |(height, value, this)| {
                let value = transform(height, value);
                last.add_at(height, this, value)
            },
            exit,
        )?;
        self.compute_cents(max_from, price_cents, exit)
    }

    pub fn compute_from_pair<S1, S2>(
        &mut self,
        max_from: Height,
        price_cents: &impl ReadableVec<Height, Cents>,
        source1: &impl ReadableVec<Height, S1>,
        source2: &impl ReadableVec<Height, S2>,
        mut transform: impl FnMut(Height, S1, S2) -> Sats,
        exit: &Exit,
    ) -> Result<()>
    where
        S1: VecValue,
        S2: VecValue,
    {
        let last = &mut self.last_sats;
        self.cumulative.sats.height.compute_transform2(
            max_from,
            source1,
            source2,
            |(height, value1, value2, this)| {
                let value = transform(height, value1, value2);
                last.add_at(height, this, value)
            },
            exit,
        )?;
        self.compute_cents(max_from, price_cents, exit)
    }

    pub fn compute_cents(
        &mut self,
        max_from: Height,
        price_cents: &impl ReadableVec<Height, Cents>,
        exit: &Exit,
    ) -> Result<()> {
        let last = &mut self.last_cents;
        Ok(self.cumulative.cents.height.compute_transform2(
            max_from,
            &self.block.sats.height,
            price_cents,
            |(height, sats, price, this)| {
                let value = sats.value_at(price);
                last.add_at(height, this, value)
            },
            exit,
        )?)
    }
}
