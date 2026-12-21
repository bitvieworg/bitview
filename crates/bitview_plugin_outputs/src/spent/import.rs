use bitview_plugin_mappings::{HeightOfVec, Vecs as MappingsVecs};
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::Database;

use super::{SpendingIndex, Vecs};

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
    ) -> Result<Self> {
        let spending_txin_index = SpendingIndex::import(db, version)?;
        Ok(Vecs {
            unpublished: None,
            spending_txin_height: HeightOfVec::new(
                "spending_txin_height",
                spending_txin_index.view(),
                &mappings.input_heights,
            ),
            spending_txin_index,
        })
    }
}
