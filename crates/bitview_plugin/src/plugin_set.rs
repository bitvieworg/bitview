use std::{any::Any, sync::Arc};

use bitview_error::Result;
use bitview_primitives::Transaction;

use crate::{Plugin, UpdateContext};

/// Result of the initial full computation before Bitview starts serving reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootstrapAction {
    /// The composition is ready to publish.
    Ready,
    /// Drop and reimport the complete composition to reclaim transient memory.
    Reimport,
}

impl BootstrapAction {
    /// Runs the next composition stage only when the current stage is ready.
    pub fn then_compute(self, compute: impl FnOnce() -> Result<()>) -> Result<Self> {
        if self == Self::Ready {
            compute()?;
        }
        Ok(self)
    }
}

/// Statically composed collection of Bitview plugins.
pub trait PluginSet: Send + Sync {
    /// Visits every active plugin exactly once.
    fn for_each_plugin<'a>(&'a self, visit: &mut dyn FnMut(&'a dyn Plugin));

    /// The composition's plugin of type `T`, if it has one: how a reader uses a plugin the
    /// composition may leave out. Walks every plugin, so readers call it once, when built.
    fn plugin<T: Plugin>(&self) -> Option<&T>
    where
        Self: Sized,
    {
        let mut found = None;
        self.for_each_plugin(&mut |plugin| {
            found = found.or_else(|| (plugin as &dyn Any).downcast_ref::<T>());
        });
        found
    }
}

/// Writable plugin composition that participates in Bitview's update loop.
pub trait ComputePluginSet: PluginSet {
    /// Performs the complete initial computation before reads are published.
    fn bootstrap_compute(&mut self, context: UpdateContext<'_>) -> Result<BootstrapAction>;

    /// Computes one steady-state update and returns whether its chain moved: false when it
    /// neither rolled back nor appended a block (no new block, or the reader failed at the first
    /// one). False skips the commit, so whatever the composition changed in that call stays
    /// unpublished: return it only when nothing readers see has changed.
    fn compute(&mut self, context: UpdateContext<'_>) -> Result<bool>;

    /// Does the next part, a second or so, of what the computations left for after the publication, and returns whether
    /// there may be more: called between updates. Whoever reads what is left is told that it isn't there yet.
    /// Compositions delegate it to the default composition.
    fn catch_up(&mut self, context: UpdateContext<'_>) -> Result<bool>;

    /// Commits the pipeline-wide publication cursor after a computation. `complete` is false
    /// after a bootstrap pass that computed only part of the composition
    /// ([`BootstrapAction::Reimport`]). Compositions delegate it to the default composition: it
    /// is what advances the published lengths.
    fn commit(&mut self, complete: bool) -> Result<()>;

    /// Writes what [`Self::commit`] published from memory, before the next update, and hands
    /// readers the state that waited for the publication. Compositions delegate it to the default
    /// composition.
    fn write_published(&mut self) -> Result<()>;

    /// Reads what an update of a block holding `txs` would read, so that update finds it in
    /// memory: called between updates with the likely next block. Reads only. Compositions
    /// delegate it to the default composition.
    fn warm(&self, txs: &[Arc<Transaction>]);
}
