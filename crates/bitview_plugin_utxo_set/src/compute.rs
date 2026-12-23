use std::io;

use bitview_compute::prepare_computed;
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::Count;
use bitview_error::{Error, Result};
use bitview_primitives::{Sats, Version};
use tracing::info;
use vecdb::{AnyStoredVec, WritableVec};

use crate::{Dependencies, Vecs};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            spends,
            creations,
            from,
            end,
        } = dependencies;
        let end = end.min(creations.end()).min(spends.end());
        let version = Version::TWO
            + Version::from(creations.version() as u32)
            + Version::from(spends.version() as u32);
        let start = prepare_computed(
            [
                &mut self.supply as &mut dyn AnyStoredVec,
                &mut self.count.height,
            ],
            version,
            usize::from(from).min(end),
            context.exit(),
        )?;
        let exit = context.exit();
        // The one long start of an upgrade that moves the snapshots, under the exit lock throughout:
        // said first, as a silent wait reads as a hang.
        let from = self.history.laid_out_through(start);
        if from < start {
            info!(
                "UTXO set: laying out its snapshots again, once after an upgrade: {} blocks. The server \
                 answers after it; stopped before then, it goes on at the next start",
                start - from
            );
        } else {
            context.announce("UTXO set", start..end);
        }
        let _lock = exit.lock();
        // From zero, or laying the snapshots out again, this takes half a minute under the guard, so
        // every block replayed asks, those below `start` too: a history whose advance ends early
        // resumes at `start` again.
        self.history
            .advance(start, end, spends, creations, |height, amount| {
                exit.check().map_err(io::Error::other)?;
                if height >= start {
                    self.supply.push(Sats::new(amount.sats));
                    self.count.height.push(Count::from(amount.count));
                }
                Ok(())
            })
            .or_else(|error| {
                exit.check()?;
                Err(Error::from(error))
            })?;
        self.supply.write()?;
        self.count.height.write()?;
        self.db.flush();
        Ok(())
    }
}
