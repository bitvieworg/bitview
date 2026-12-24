use std::{array, iter, ops::Range};

use bitview_cohort::{AgeAggregate, AgeAggregateId, AgeRange, AgeRangeId};
use bitview_compute::{Inputs, WRITE_INTERVAL, collect_cohort_weights, write_locked};
use bitview_primitives::BoundedRatio;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{AnyStoredVec, AnyVec, Cursor, ReadableVec};

use super::{
    CostBasisVecs,
    metric_buckets::{CohortBlock, MetricBuckets},
};
use crate::{COMPUTE_VERSION, UrpdCells, UrpdConsumer, UrpdHistory, UrpdTiles, UrpdWalkConsumer};

const COHORTS: usize = AgeAggregateId::ALL.len();

/// Reusable scratch buffer kept across tip updates by a cost-basis [`UrpdWalkConsumer`].
pub type CostBasisScratch = MetricBuckets;

/// Builds an [`UrpdWalkConsumer`] that walks the weighted URPD over `recompute_from..` and pushes
/// every cohort's cost basis (`cohorts` and `in_loss`, their weighted supplies in loss, in
/// `AgeAggregateId::ALL` order). `supplies` give the stored rows their version, no value.
#[allow(clippy::too_many_arguments)]
pub fn cost_basis_consumer<'a>(
    scratch: &'a mut CostBasisScratch,
    mut cohorts: [&'a mut CostBasisVecs; COHORTS],
    version: Version,
    recompute_from: usize,
    urpd: &UrpdHistory,
    weights: AgeRange<&'a (impl ReadableVec<Height, BoundedRatio> + Sync)>,
    supplies: AgeRange<&'a impl ReadableVec<Height, Sats>>,
    in_loss: [&'a (impl ReadableVec<Height, Sats> + Sync); COHORTS],
    spot: &'a (impl ReadableVec<Height, Cents> + Sync),
    exit: &'a Exit,
) -> Result<UrpdWalkConsumer<'a>> {
    let mut inputs = Inputs::new(
        version + COMPUTE_VERSION + urpd.version(),
        iter::once(spot as &dyn AnyVec)
            .chain(weights.iter().map(|v| *v as &dyn AnyVec))
            .chain(supplies.iter().map(|v| *v as &dyn AnyVec))
            .chain(in_loss.iter().map(|v| *v as &dyn AnyVec)),
    );
    inputs.len = inputs.len.min(urpd.len());
    let rows = inputs.prepare(
        stored_vecs_mut(&mut cohorts).collect::<Vec<_>>(),
        recompute_from,
        exit,
    )?;
    let consumer = CostBasisConsumer {
        rows,
        cohorts,
        age_ranges: array::from_fn(|i| AgeAggregateId::ALL[i].age_range_ids()),
        weights,
        in_loss,
        spot,
        exit,
    };
    Ok(UrpdWalkConsumer::new(consumer, scratch))
}

struct CostBasisConsumer<'a, W, L, P> {
    rows: Range<usize>,
    cohorts: [&'a mut CostBasisVecs; COHORTS],
    age_ranges: [&'static [AgeRangeId]; COHORTS],
    weights: AgeRange<&'a W>,
    in_loss: [&'a L; COHORTS],
    spot: &'a P,
    exit: &'a Exit,
}

struct Worker<'w, W, L, P>
where
    W: ReadableVec<Height, BoundedRatio>,
    L: ReadableVec<Height, Sats>,
    P: ReadableVec<Height, Cents>,
{
    weights: AgeRange<Cursor<'w, Height, BoundedRatio, W>>,
    in_loss: [Cursor<'w, Height, Sats, L>; COHORTS],
    spot: Cursor<'w, Height, Cents, P>,
}

impl<W, L, P> UrpdConsumer for CostBasisConsumer<'_, W, L, P>
where
    W: ReadableVec<Height, BoundedRatio> + Sync,
    L: ReadableVec<Height, Sats> + Sync,
    P: ReadableVec<Height, Cents> + Sync,
{
    const TILED: bool = true;
    type Scratch = CostBasisScratch;
    type Worker<'w>
        = Worker<'w, W, L, P>
    where
        Self: 'w;
    type Output = AgeAggregate<CohortBlock>;

    fn range(&self) -> Range<usize> {
        self.rows.clone()
    }

    fn worker(&self, Range { start, end }: Range<usize>) -> Worker<'_, W, L, P> {
        Worker {
            weights: AgeRange::from_fn(|age| {
                age.select(&self.weights).bounded_cursor_at(start, end)
            }),
            in_loss: self.in_loss.map(|sats| sats.bounded_cursor_at(start, end)),
            spot: self.spot.bounded_cursor_at(start, end),
        }
    }

    fn compute(
        &self,
        worker: &mut Worker<'_, W, L, P>,
        buckets: &mut CostBasisScratch,
        height: Height,
        cells: &UrpdCells,
        tiles: Option<&UrpdTiles>,
    ) -> Self::Output {
        let tiles = tiles.expect("tiled consumer requires tiles");
        let close = worker
            .spot
            .get(usize::from(height))
            .expect("validated spot range");
        let in_loss = worker.in_loss.each_mut().map(|sats| {
            sats.get(usize::from(height))
                .expect("validated supply in loss range")
        });
        let weights = collect_cohort_weights(height, &mut worker.weights);
        buckets.compute(cells, tiles, &weights, self.age_ranges, close, in_loss)
    }

    fn consume(&mut self, height: Height, block: Self::Output) -> Result<()> {
        push_block(&mut self.cohorts, &block);
        let next = usize::from(height) + 1;
        if next.is_multiple_of(WRITE_INTERVAL) || next == self.rows.end {
            write_locked(stored_vecs_mut(&mut self.cohorts), self.exit)?;
        }
        Ok(())
    }
}

fn push_block(
    cohorts: &mut [&mut CostBasisVecs; COHORTS],
    block: &AgeAggregate<CohortBlock>,
) {
    for (&id, cohort) in AgeAggregateId::ALL.iter().zip(cohorts.iter_mut()) {
        let block = id.select(block);
        cohort.push(
            &block.cost_basis,
            &block.supply_density,
            &block.capital_density,
        );
    }
}

fn stored_vecs_mut<'a>(
    cohorts: &'a mut [&mut CostBasisVecs; COHORTS],
) -> impl Iterator<Item = &'a mut dyn AnyStoredVec> {
    cohorts
        .iter_mut()
        .flat_map(|cohort| cohort.stored_vecs_mut())
}
