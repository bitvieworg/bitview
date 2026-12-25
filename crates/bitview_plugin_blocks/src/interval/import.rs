use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{LazyWindowStartVec, PerBlockCumulativeAverage, shapes::Windows};
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::Database;

use super::Vecs;

impl Vecs {
    pub fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let interval = PerBlockCumulativeAverage::import(
            db,
            "block_interval",
            // ONE: the total is the time that passed; a clock's step back used to stay in it.
            version + Version::ONE,
            mappings,
            window_starts,
        )?;

        Ok(Self(interval))
    }
}
