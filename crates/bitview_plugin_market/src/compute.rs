use bitview_compute::try_join;
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_error::Result;

use super::Vecs;
use crate::Dependencies;

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            indexer,
            price: prices,
            mappings,
        } = dependencies;
        let exit = context.exit();

        try_join(
            || self.ath.compute(indexer, prices, mappings, exit),
            || {
                try_join(
                    || {
                        self.range
                            .compute(indexer, prices, &mappings.lookback, exit)
                    },
                    || {
                        self.moving_average
                            .compute(indexer, mappings, prices, exit)
                    },
                )
            },
        )?;
        self.power_law.compute(indexer, prices, mappings, exit)
    }
}
