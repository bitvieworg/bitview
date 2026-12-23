use bitview_plugin::ImportContext;
use bitview_plugin_blocks::DifficultyVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;

use super::{STORAGE, Vecs, hash, rewards};

impl Vecs {
    pub fn import(
        context: ImportContext<'_>,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
        difficulty: &DifficultyVecs,
    ) -> Result<Self> {
        let db = STORAGE.open_database(context, 1_000_000)?;
        let version = STORAGE.schema_version();

        let rewards = rewards::Vecs::import(&db, version, mappings, window_starts)?;
        let hash = hash::Vecs::import(&db, version, mappings, difficulty)?;

        let this = Self {
            db,
            rewards,
            hash,
        };
        STORAGE.finalize_database(&this.db)?;
        Ok(this)
    }
}
