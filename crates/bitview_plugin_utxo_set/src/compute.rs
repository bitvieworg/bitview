use std::io;

use bitview_compute::prepare_computed;
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::Count;
use bitview_error::{Error, Result};
use bitview_primitives::{Sats, Version};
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
        let _lock = exit.lock();
        // From zero this takes half a minute under the guard, so each block asks: a history whose
        // advance ends early resumes at `start` again.
        self.history
            .advance(start, end, spends, creations, |_, amount| {
                exit.check().map_err(io::Error::other)?;
                self.supply.push(Sats::new(amount.sats));
                self.count.height.push(Count::from(amount.count));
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
