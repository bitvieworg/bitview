use std::sync::Arc;

use bitview_compute::{WRITE_INTERVAL, prepare_computed, write_chunks, write_locked};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::Float64;
use bitview_vecs::first_price_height;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_oracle::{
    START_HEIGHT, bin_to_cents, cents_to_bin, pre_oracle_prices_from,
};
use bitview_primitives::{Cents, Version};
use tracing::info;
use vecdb::{AnyStoredVec, AnyVec, VecIndex, WritableVec};

use crate::{Dependencies, Vecs, feed_blocks, warm_oracle};

impl Vecs {
    fn compute_prices(&mut self, dependencies: Dependencies<'_>, exit: &Exit) -> Result<()> {
        let Dependencies { indexer, mappings } = dependencies;
        let starting_height = indexer.compute_start().height;

        let source_version: Version = [
            indexer.vecs().transactions.txid.version(),
            indexer.vecs().transactions.first_tx_index.version(),
            indexer.vecs().outputs.first_txout_index.version(),
            indexer.vecs().transactions.first_txout_index.version(),
            indexer.vecs().outputs.value.version(),
            indexer.vecs().outputs.output_type.version(),
        ]
        .into_iter()
        .sum();
        let total_heights = mappings.timestamp.monotonic.len();
        if first_price_height().is_none() {
            // No BTC/USD history on this chain: one missing price per block keeps dependents
            // aligned to heights without inventing prices. The oracle never runs here.
            let start = prepare_computed(
                [&mut self.spot.cents.height],
                source_version,
                starting_height.to_usize(),
                exit,
            )?;
            for chunk in write_chunks(start..total_heights) {
                for _ in chunk {
                    self.spot.cents.height.push(Cents::NAN);
                }
                write_locked([&mut self.spot.cents.height], exit)?;
            }
            return Ok(());
        }
        let start = prepare_computed(
            [
                &mut self.spot.cents.height as &mut dyn AnyStoredVec,
                &mut self.oracle_bin,
            ],
            source_version,
            starting_height.to_usize(),
            exit,
        )?;
        // The retained oracle continues exactly where the stored prices end; otherwise it is
        // rebuilt from the stored answers and the blocks it still weighs (the same state).
        let mut oracle = self
            .oracle
            .take()
            .and_then(|(next, oracle)| (next == start).then_some(oracle));
        // Unpacked from its first line, so read through once for all its chunks.
        let mut table = None;
        let mut logged = 0;
        // Saved every WRITE_INTERVAL heights and where the table ends, so a stopped pass resumes from
        // its last save.
        let table_end = START_HEIGHT.clamp(start, total_heights);
        for chunk in write_chunks(start..table_end).chain(write_chunks(table_end..total_heights)) {
            if chunk.start < START_HEIGHT {
                let table = table.get_or_insert_with(|| pre_oracle_prices_from(chunk.start));
                for cents in table.take(chunk.len()) {
                    self.spot.cents.height.push(cents);
                    self.oracle_bin
                        .push(Float64::from(cents_to_bin(f64::from(cents))));
                }
            } else {
                let oracle = match &mut oracle {
                    Some(oracle) => oracle,
                    None => {
                        oracle.insert(warm_oracle(indexer, &self.oracle_bin, chunk.start, None)?)
                    }
                };
                feed_blocks(oracle, indexer, chunk.clone(), |_, ref_bin| {
                    self.spot.cents.height.push(bin_to_cents(ref_bin));
                    self.oracle_bin.push(Float64::from(ref_bin));
                })?;
                let tenths = (chunk.end - start) * 10 / (total_heights - start);
                if total_heights - start > WRITE_INTERVAL && tenths > logged {
                    logged = tenths;
                    info!("Oracle price computation: {}%", tenths * 10);
                }
            }
            write_locked(
                [
                    &mut self.spot.cents.height as &mut dyn AnyStoredVec,
                    &mut self.oracle_bin,
                ],
                exit,
            )?;
        }
        self.oracle = oracle.map(|oracle| (total_heights, oracle));
        self.published_oracle.store(
            self.oracle
                .as_ref()
                .map(|(next, oracle)| Arc::new((*next, oracle.clone()))),
        );

        Ok(())
    }
}

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        self.compute_prices(dependencies, context.exit())
    }
}
