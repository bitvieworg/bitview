use std::{ops::Range, time::Duration};

use bitview_exit::Exit;
use tracing::info;
use vecdb::Database;

use crate::Progress;

/// How long compaction waits after an update, off its save path: the next block often lands
/// first and reuses the freed space.
const COMPACTION_DELAY: Duration = Duration::from_secs(5);

/// An update with more blocks than this to compute is catching up. Low with debug assertions, so that the regtest gate's
/// short chain goes the way mainnet does.
pub const CATCH_UP_BLOCKS: u32 = if cfg!(debug_assertions) { 400 } else { 10_000 };

/// Shared control state for one complete plugin-composition update.
#[derive(Clone, Copy)]
pub struct UpdateContext<'a> {
    exit: &'a Exit,
    progress: &'a Progress,
}

impl<'a> UpdateContext<'a> {
    pub const fn new(exit: &'a Exit, progress: &'a Progress) -> Self {
        Self { exit, progress }
    }

    pub const fn exit(self) -> &'a Exit {
        self.exit
    }

    pub const fn progress(self) -> &'a Progress {
        self.progress
    }

    /// Says what is about to be computed, for a step that logs nothing until its end: from zero it takes up to minutes,
    /// and a silent wait reads as a hang. Nothing is said of the few blocks of a normal update.
    pub fn announce(self, what: &str, blocks: Range<usize>) {
        if blocks.len() > CATCH_UP_BLOCKS as usize {
            info!("{what}: computing {} blocks", blocks.len());
        }
    }

    /// Schedules deferred compaction as a background task, unless the database has nothing to
    /// reclaim: a wait, then compaction under the shutdown lock, so a quit during the wait never
    /// waits for it, and none starts once a shutdown is pending (the next run reclaims). A join
    /// during the wait cancels it and leaves the space marked to reclaim: that keeps it off the
    /// path of the database's next update, which joins before writing and schedules it again
    /// once it succeeds, and lets a drop skip it. Nothing else may join the database before that
    /// update, or every compaction would be cancelled. A plugin computed outside
    /// [`crate::ComputePlugin::compute`] (a consumer of the shared walk) calls this itself once
    /// its computation succeeds.
    pub fn compact_database(self, db: &Database) {
        if !db.needs_compaction() {
            return;
        }
        let exit = self.exit.clone();
        db.run_bg(move |db| {
            if !db.bg_sleep(COMPACTION_DELAY) {
                return Ok(());
            }
            let _lock = exit.lock();
            // Asked under the guard, so no signal slips in between.
            if exit.is_shutting_down() {
                return Ok(());
            }
            db.compact()
        });
    }
}
