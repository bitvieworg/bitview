use std::mem;

use bitview_cohort::AgeRange;
use bitview_compute::{Inputs, write_chunks, write_locked};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_traversable::Traversable;
use bitview_urpd::{UrpdWalkConsumer, cost_basis_consumer};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::Height;
use vecdb::{AnyStoredVec, AnyVec, ReadableVec};

use crate::{
    Dependencies, Vecs,
    model::{AgeBand, PrimaryBatch},
};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        self.compute_primary(dependencies, context)?;
        let mut walk = mem::take(&mut self.urpd_walk);
        let result = self
            .cost_basis_consumer(dependencies, context.exit())
            .and_then(|consumer| walk.run(dependencies.urpd, &mut [consumer]));
        self.urpd_walk = walk;
        result
    }
}

impl Vecs {
    /// Everything but the mobile cost basis, which the age ranges computed here weight.
    /// Checking `Plugin::storage().available()` is the composer's job when calling phases
    /// directly instead of [`ComputePlugin::compute`].
    pub fn compute_primary(
        &mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let exit = context.exit();
        exit.check()?;
        self.db.sync_bg_tasks()?;
        let Dependencies {
            indexer,
            urpd: _,
            mappings,
            price,
            age,
        } = dependencies;
        let spot = &price.spot.cents.height;
        let starting_lengths = indexer.compute_start();
        let transfer_volumes = AgeRange::from_fn(|id| {
            &id.select(&age.ranges)
                .activity
                .transfer_volume
                .value
                .cumulative
                .sats
                .height
        });
        let accounting = age.accounting_sources();
        let coindays_created =
            AgeRange::from_fn(|id| &id.select(&age.ranges).coindays_created.cumulative.height);

        let timestamps = &mappings.timestamp.monotonic;
        let mut inputs = Inputs::new(
            accounting.version(),
            [timestamps as &dyn AnyVec, spot]
                .into_iter()
                .chain(transfer_volumes.iter().map(|vec| *vec as &dyn AnyVec))
                .chain(coindays_created.iter().map(|vec| *vec as &dyn AnyVec)),
        );
        inputs.len = inputs.len.min(accounting.min_len());
        let range = inputs.prepare(
            self.primary_vecs_mut().collect::<Vec<_>>(),
            usize::from(starting_lengths.height),
            exit,
        )?;
        if range.end == 0 {
            return Ok(());
        }

        context.announce("Coinflow", range.clone());

        let genesis_timestamp = timestamps
            .collect_one(Height::ZERO)
            .expect("timestamps cover the nonempty range");
        let bounds = AgeBand::all();
        let mut batch = PrimaryBatch::default();
        for chunk in write_chunks(range) {
            batch.collect_into(
                timestamps,
                &transfer_volumes,
                &coindays_created,
                &accounting,
                chunk.start,
                chunk.end,
            );
            let values = batch.primary_values_batch(genesis_timestamp, &bounds);
            let spots = spot.collect_range_at(chunk.start, chunk.end);
            for (values, spot) in values.iter().zip(spots) {
                self.age_ranges.push(values);
                self.aggregate.sources.push(&values.cohorts, spot);
            }
            write_locked(self.primary_vecs_mut(), exit)?;
        }

        Ok(())
    }

    /// Readies the mobile cost-basis consumer for a shared [`bitview_urpd::UrpdWalk`].
    pub fn cost_basis_consumer<'a>(
        &'a mut self,
        dependencies: Dependencies<'a>,
        exit: &'a Exit,
    ) -> Result<UrpdWalkConsumer<'a>> {
        let supplies = dependencies.age.age_supplies();
        let weights = self.age_ranges.urpd_weight_sources();
        cost_basis_consumer(
            &mut self.cost_basis_scratch,
            self.aggregate
                .cohorts
                .as_array_mut()
                .map(|cohort| &mut cohort.mobile.cost_basis),
            dependencies.age.all_supply().version(),
            usize::from(dependencies.indexer.compute_start().height),
            dependencies.urpd,
            weights,
            supplies,
            self.aggregate.sources.weighted_supply_in_loss.as_array(),
            &dependencies.price.spot.cents.height,
            exit,
        )
    }

    fn primary_vecs_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.age_ranges
            .iter_any_stored_mut()
            .chain(self.aggregate.sources.iter_any_stored_mut())
    }
}
