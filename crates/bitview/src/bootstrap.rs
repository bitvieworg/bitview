use std::{collections::HashSet, fs, path::Path, thread::sleep, time::Duration};

use bitview_plugin::{
    BootstrapAction, ComputePluginSet, ImportContext, PluginId, PluginStorage, UpdateContext,
};
use bitview_error::{Error, IoAt, Result};
use bitview_logger::NOW;
use tracing::{info, warn};
use vecdb::free_space;

use crate::update::bootstrap_update;

fn sync_plugin_dirs(
    context: ImportContext<'_>,
    plugin_ids: impl Iterator<Item = PluginId>,
) -> Result<()> {
    let mut active_ids = HashSet::new();
    for id in plugin_ids {
        if !active_ids.insert(id) {
            return Err(Error::Internal("Duplicate plugin ID"));
        }
    }

    let plugins_path = PluginStorage::plugins_path(context);
    for id in &active_ids {
        let path = plugins_path.join(id.as_str());
        fs::create_dir_all(&path).at(&path)?;
    }
    PluginStorage::remove_plugin_data(
        context,
        |name| active_ids.iter().any(|id| name == id.as_str()),
        "no plugin of this build uses it",
    )
}

/// Says what lacks room on the disk of `dir`, if that is why the start failed, and waits until the disk has it.
fn wait_for_room(error: Error, dir: &Path, context: UpdateContext<'_>) -> Result<()> {
    let Some(room) = error.no_room() else {
        return Err(error);
    };
    context.progress().clear();
    let free = free_space(dir).at(dir)?;
    warn!(
        target: NOW,
        "{room} of {}, which has {}. It goes on by itself once there is room",
        dir.display(),
        free / 1_000_000_000
    );
    // (Slept first: what the failed start gave back can make the room at once, and the next one fail the same way.)
    loop {
        context.exit().park_if_shutting_down();
        sleep(Duration::from_secs(5));
        if free_space(dir).at(dir)? >= room.bytes {
            break;
        }
    }
    info!(target: NOW, "The room is there, loading the data");
    Ok(())
}

/// Imports and fully computes a composition before it can be published.
///
/// A composition may request one or more complete drop/reimport cycles to
/// reclaim transient memory accumulated during its initial computation.
/// Every entry under the shared plugin-data directory that is not claimed by
/// the imported composition is removed before computation begins.
///
/// Each import runs under the shutdown lock, since imports write (resets, compaction, data
/// removal): a soft quit waits for it, so an import must not block on outside services.
///
/// Where the disk lacks the room for a step ([`Error::NoRoom`]), the start begins again once it has it.
pub fn bootstrap<P>(
    import_context: ImportContext<'_>,
    mut import: impl FnMut(ImportContext<'_>) -> Result<P>,
    update_context: UpdateContext<'_>,
) -> Result<P>
where
    P: ComputePluginSet,
{
    let mut start = || -> Result<(P, BootstrapAction)> {
        let lock = import_context.exit().lock();
        let mut plugins = import(import_context)?;
        let mut plugin_ids = Vec::new();
        plugins.for_each_plugin(&mut |plugin| plugin_ids.push(plugin.id()));
        sync_plugin_dirs(import_context, plugin_ids.into_iter())?;
        drop(lock);
        let action = bootstrap_update(&mut plugins, update_context)?;
        Ok((plugins, action))
    };
    let mut needs_final_reimport = false;

    loop {
        let (plugins, action) = match start() {
            Ok(started) => started,
            Err(error) => {
                wait_for_room(error, &PluginStorage::plugins_path(import_context), update_context)?;
                continue;
            }
        };
        match action {
            BootstrapAction::Ready if needs_final_reimport => needs_final_reimport = false,
            BootstrapAction::Ready => {
                bitview_alloc::collect();
                return Ok(plugins);
            }
            BootstrapAction::Reimport => needs_final_reimport = true,
        }

        info!("Reloading plugins to release temporary startup memory...");
        drop(plugins);
        bitview_alloc::collect();
    }
}
