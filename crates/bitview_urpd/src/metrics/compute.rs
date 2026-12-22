use std::{array, iter};

use bitview_cohort::{AgeAggregate, AgeAggregateId, AgeRange};
use bitview_compute::{Inputs, WRITE_INTERVAL, collect_cohort_weights, write_locked};
use bitview_primitives::{BoundedRatio, CostBasisByPercentile};
use bitview_vecs::Density;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, Sats, Version};
use vecdb::{AnyStoredVec, AnyVec, ReadableVec};

use super::{
    CostBasisVecs,
    metric_buckets::{CohortBlock, MetricBuckets},
};
use crate::{COMPUTE_VERSION, UrpdHistory, UrpdWalkConsumer, urpd_consumer};

const COHORTS: usize = AgeAggregateId::ALL.len();

/// Reusable scratch buffer kept across tip updates by a cost-basis [`UrpdWalkConsumer`].
pub type CostBasisScratch = MetricBuckets;

/// Builds an [`UrpdWalkConsumer`] that walks the weighted URPD over `recompute_from..`, pushes
/// every cohort's cost basis (`cohorts` and `in_loss`, their weighted supplies in loss, in
/// `AgeAggregateId::ALL` order), and finishes by storing `spot` divided by each mean price.
#[allow(clippy::too_many_arguments)]
pub fn cost_basis_consumer<'a>(
    scratch: &'a mut CostBasisScratch,
    mut cohorts: [&'a mut CostBasisVecs; COHORTS],
    version: Version,
    recompute_from: usize,
    urpd: &UrpdHistory,
    weights: AgeRange<&'a (impl ReadableVec<Height, BoundedRatio> + Sync)>,
    supplies: AgeRange<&'a (impl ReadableVec<Height, Sats> + Sync)>,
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
    let end = rows.end;
    let from = Height::from(recompute_from);
    let age_ranges: [_; COHORTS] = array::from_fn(|i| AgeAggregateId::ALL[i].age_range_ids());
    Ok(urpd_consumer::<true, _, _, _, _>(
        rows,
        scratch,
        cohorts,
        move |blocks| Worker {
            spot: spot.bounded_cursor_at(blocks.start, blocks.end),
            supplies: AgeRange::from_fn(|age| {
                (*age.select(&supplies)).bounded_cursor_at(blocks.start, blocks.end)
            }),
            weights: AgeRange::from_fn(|age| {
                (*age.select(&weights)).bounded_cursor_at(blocks.start, blocks.end)
            }),
            in_loss: in_loss.map(|sats| sats.bounded_cursor_at(blocks.start, blocks.end)),
        },
        move |worker, buckets, height, cells, tiles| {
            let tiles = tiles.expect("tiled consumer requires tiles");
            let close = worker
                .spot
                .get(usize::from(height))
                .expect("validated spot range");
            let in_loss = worker.in_loss.each_mut().map(|sats| {
                sats.get(usize::from(height))
                    .expect("validated supply in loss range")
            });
            let supplies = AgeRange::try_from_fn(|age| {
                age.select_mut(&mut worker.supplies)
                    .get(usize::from(height))
                    .ok_or(())
            })
            .ok();
            let Some(weights) = supplies
                .as_ref()
                .and_then(|s| collect_cohort_weights(height, &mut worker.weights, s))
            else {
                return Ok(None);
            };
            Ok(Some(
                buckets.compute(cells, tiles, &weights, age_ranges, close, in_loss),
            ))
        },
        move |cohorts, height, block| {
            push_block(cohorts, block.as_ref());
            let next = usize::from(height) + 1;
            if next.is_multiple_of(WRITE_INTERVAL) || next == end {
                write_locked(stored_vecs_mut(cohorts), exit)?;
            }
            Ok(())
        },
        move |cohorts| {
            cohorts
                .iter_mut()
                .try_for_each(|cohort| cohort.compute_ratios(from, spot, exit))
        },
    ))
}

fn push_block(
    cohorts: &mut [&mut CostBasisVecs; COHORTS],
    block: Option<&AgeAggregate<CohortBlock>>,
) {
    for (&id, cohort) in AgeAggregateId::ALL.iter().zip(cohorts.iter_mut()) {
        match block {
            Some(block) => {
                let block = id.select(block);
                cohort.push(
                    &block.cost_basis,
                    &block.supply_density,
                    &block.capital_density,
                );
            }
            None => cohort.push(&CostBasisByPercentile::NAN, &Density::NAN, &Density::NAN),
        }
    }
}

fn stored_vecs_mut<'a>(
    cohorts: &'a mut [&mut CostBasisVecs; COHORTS],
) -> impl Iterator<Item = &'a mut dyn AnyStoredVec> {
    cohorts
        .iter_mut()
        .flat_map(|cohort| cohort.stored_vecs_mut())
}

/// One segment's cursors.
struct Worker<P, S, W, L> {
    spot: P,
    supplies: AgeRange<S>,
    weights: AgeRange<W>,
    in_loss: [L; COHORTS],
}
