use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_indexer::{genesis_output, overwritten_output};
use bitview_error::Result;
use bitview_primitives::Sats;

use crate::{Dependencies, Vecs};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            indexer,
            unspendable_value,
            mining,
            price,
        } = dependencies;

        self.compute_unspendable_script(indexer, context)?;
        self.burned.compute_from_pair(
            indexer.compute_start().height,
            &price.spot.cents.height,
            unspendable_value,
            &mining.rewards.unclaimed.block.sats.height,
            |height, unspendable, unclaimed| {
                let genesis = genesis_output(height).unwrap_or(Sats::ZERO);
                // A BIP30 duplicate coinbase made the output it overwrote unspendable.
                let overwritten =
                    overwritten_output(height).map_or(Sats::ZERO, |(_, lost)| lost.value);
                genesis + unspendable + unclaimed + overwritten
            },
            context.exit(),
        )
    }
}
