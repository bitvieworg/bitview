use std::mem;

use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_urpd::{UrpdWalkConsumer, cost_basis_consumer};
use bitview_error::Result;
use bitview_exit::Exit;
use rayon::join;
use vecdb::AnyVec;

use super::Vecs;
use crate::Dependencies;

impl Vecs {
    /// Everything but the awake cost basis, which the age ranges computed here weight.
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
            price: prices,
            inflation_rate,
            volume_1y,
            subsidy_cents,
            age,
            holders,
        } = dependencies;
        let inflation_rate = &inflation_rate.fixed.height;
        let all_chain = holders.all_chain_sources();

        // Reserve risk reads only dependencies: it runs beside the whole chain below.
        let (primary, reserve_risk) = join(
            || -> Result<()> {
                // Activity (liveliness, vaultedness, etc.) and the age ranges are independent.
                let (activity, age_ranges) = join(
                    || self.activity.compute(indexer, age, &all_chain.supply, exit),
                    || self.age_ranges.compute(indexer, age, exit),
                );
                activity?;
                age_ranges?;

                // Age-range supply is lazy over the same cached inputs as aggregates.
                // Adjusted and value compute independently.
                let (aggregate, (adjusted, value)) = join(
                    || {
                        let spot = &prices.spot.cents.height;
                        self.aggregate.compute(indexer, age, &self.age_ranges, spot, exit)
                    },
                    || {
                        join(
                            || {
                                self.adjusted.compute(
                                    indexer,
                                    inflation_rate,
                                    volume_1y,
                                    &all_chain,
                                    &self.activity,
                                    exit,
                                )
                            },
                            || {
                                self.value
                                    .compute(indexer, prices, age, &self.activity, exit)
                            },
                        )
                    },
                );
                aggregate?;
                adjusted?;
                value?;

                // Cap depends on activity + value, pricing on cap.
                self.caps
                    .compute(indexer, holders, subsidy_cents, &self.activity, &self.value, exit)?;
                let from = indexer.compute_start().height;
                self.prices
                    .compute(from, holders, &self.supply, &self.caps, exit)?;
                self.prices
                    .compute_ratios(from, &prices.spot.cents.height, &self.caps, exit)?;
                self.prices.compute_sums(
                    from,
                    &prices.spot.usd.height,
                    &holders.cohorts.all.activity.coindays_destroyed.block.height,
                    &all_chain.market_cap,
                    &mappings.timestamp.monotonic,
                    exit,
                )
            },
            || {
                self.reserve_risk
                    .compute(indexer, mappings, prices, holders, exit)
            },
        );
        primary?;
        reserve_risk?;

        Ok(())
    }

    /// Readies the awake cost-basis consumer for a shared [`bitview_urpd::UrpdWalk`].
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
                .map(|cohort| &mut cohort.awake.cost_basis),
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
}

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
