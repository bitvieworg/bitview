//! The room on disk that the addresses take on their way when they are worked out from the first block: for one
//! reading of the chain 8.6 bytes for each input and output, some 66 GB on mainnet, or a part of it for each of several.

use std::path::Path;

use bitview_error::{IoAt, NoRoom, Result};
use bitview_plugin::ImportContext;
use bitview_plugin_indexer::Indexer;
use vecdb::{AnyVec, free_space};

use crate::{STORAGE, addr::AddrStateVecs};

/// What a reading of the chain leaves free on the disk, for everything else that writes there meanwhile: about a month of
/// Bitcoin Core's new blocks and Bitview's own data. (Core stops when its disk runs full.)
pub(crate) const RESERVE: u64 = 10_000_000_000;

pub(crate) const WHY: &str = "Working out the data of every address needs";

/// What it leaves on the disk until the end, the new data and the last pass's lists: 3.7 bytes at block 300,000, 3.9 at
/// 432,000 and 3.5 at 981,409.
const STAYS: u64 = 4;

/// What to begin with for each while the stored data is still there: some three readings, as each leaves the room of its
/// files to the next, all but what stays.
pub(crate) const BEFORE_REPLACING: u64 = STAYS + 1;
/// And once it is gone: the byte less is for what the disk loses in between, to the blocks missed meanwhile.
pub(crate) const REPLACED: u64 = STAYS;

/// The chain's inputs and outputs.
pub(crate) fn rows(indexer: &Indexer) -> usize {
    let vecs = indexer.vecs();
    vecs.outputs.value.len() + vecs.inputs.row.len()
}

/// The room for `each` of them; `why` ends where the number follows.
pub(crate) fn no_room(indexer: &Indexer, each: u64, why: &'static str) -> NoRoom {
    NoRoom { why, bytes: RESERVE + rows(indexer) as u64 * each }
}

/// Fails where the disk of `dir` lacks that room.
pub(crate) fn ask(indexer: &Indexer, dir: &Path, each: u64, why: &'static str) -> Result<()> {
    let room = no_room(indexer, each, why);
    if free_space(dir).at(dir)? < room.bytes { Err(room.into()) } else { Ok(()) }
}

/// What an input or output of the chain takes until its address is worked out, some 8.6 bytes.
const BYTES: u64 = 9;

/// How many readings `free` bytes make of it, each filling the room that what stays of those before it left.
pub(crate) fn readings(indexer: &Indexer, free: u64) -> f32 {
    let all = free.saturating_sub(RESERVE) as f32 / rows(indexer) as f32;
    let left = |share: f32| (1.0 - share.min(0.99)).ln();
    (left(STAYS as f32 / all) / left(STAYS as f32 / BYTES as f32)).ceil()
}

/// Asks for the room before any plugin replaces what it stored, where the addresses' data is another version's.
pub fn check_room(context: ImportContext<'_>, indexer: &Indexer) -> Result<()> {
    let dir = STORAGE.path(context);
    let another = dir.exists()
        && STORAGE
            .open_database(context, 1)
            .and_then(|db| AddrStateVecs::import(&db, STORAGE.schema_version()))
            .is_err_and(|error| error.is_data_error());
    if !another {
        return Ok(());
    }
    let why = "Nothing is changed yet, and the version before still runs. This one works out the data of every address \
               again, once, and needs";
    ask(indexer, &dir, BEFORE_REPLACING, why)
}
