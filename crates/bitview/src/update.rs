use std::time::Instant;

use bitview_plugin::{BootstrapAction, ComputePluginSet, UpdateContext};
use bitview_error::Result;
use rayon::prelude::*;
use tracing::{error, info};
use vecdb::AnyStoredVec;

/// Performs one complete steady-state update and publishes it, unless its chain did not move:
/// returns whether it published. `on_publish` runs as readers first see the publication.
pub(crate) fn update<P>(
    plugins: &mut P,
    context: UpdateContext<'_>,
    on_publish: impl FnOnce(),
) -> Result<bool>
where
    P: ComputePluginSet,
{
    run(
        plugins,
        context,
        |plugins, context| {
            let moved = plugins.compute(context)?;
            Ok((moved, moved.then_some(true)))
        },
        on_publish,
    )
}

pub(crate) fn bootstrap_update<P>(
    plugins: &mut P,
    context: UpdateContext<'_>,
) -> Result<BootstrapAction>
where
    P: ComputePluginSet,
{
    run(
        plugins,
        context,
        |plugins, context| {
            let action = plugins.bootstrap_compute(context)?;
            Ok((action, Some(action == BootstrapAction::Ready)))
        },
        || (),
    )
}

/// `compute` returns its output and how to commit: `Some(complete)`, or `None` to leave the last
/// publication as it is.
fn run<P, T>(
    plugins: &mut P,
    context: UpdateContext<'_>,
    compute: impl FnOnce(&mut P, UpdateContext<'_>) -> Result<(T, Option<bool>)>,
    on_publish: impl FnOnce(),
) -> Result<T>
where
    P: ComputePluginSet,
{
    // A pending shutdown must not wait behind back-to-back updates.
    context.exit().park_if_shutting_down();
    // Readers keep the last publication (lowered to the fork once a reorg rolls back) until `commit`
    // swaps in this one; a failed compute leaves it. What the commit published from memory is
    // written before the next update.
    let start = Instant::now();
    let (output, commit) = compute(plugins, context).inspect_err(|error| {
        // Unwound to here, the work holds nothing the shutdown waits for: it ends the process,
        // perhaps before a failure returned from here is logged.
        if error.is_shutdown() {
            context.exit().park_if_shutting_down();
        } else if context.exit().is_shutting_down() {
            error!(%error, "Update failed");
        }
    })?;
    let Some(complete) = commit else {
        return Ok(output);
    };
    let _lock = context.exit().lock();
    plugins
        .commit(complete)
        .map_err(|error| error.context("commit"))?;
    info!("Update published in {:.2?}", start.elapsed());
    on_publish();
    plugins
        .write_published()
        .map_err(|error| error.context("write published state"))?;
    write_held(plugins).map_err(|error| error.context("write held rows"))?;
    Ok(output)
}

/// Writes what every plugin's vectors held back until the update was published: its rows and a
/// midnight's. In parallel, as their pages may come back from disk one by one.
fn write_held(plugins: &mut impl ComputePluginSet) -> Result<()> {
    let start = Instant::now();
    let wrote = plugins
        .iter_any_stored_mut()
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(AnyStoredVec::write_held)
        .try_reduce(|| false, |a, b| Ok(a | b))?;
    if wrote {
        info!("Wrote held rows in {:.2?}", start.elapsed());
    }
    Ok(())
}
