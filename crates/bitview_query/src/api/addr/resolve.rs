use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::{AddrHash, TypeIndex};
use bitview_primitives::{AddressBytes, OutputType};
use vecdb::ReadMode;

use crate::{Query, Result, check_bound};

impl Query {
    /// The address's type and index, if the publication `pin` has it.
    pub(crate) fn find_addr_bytes(
        &self,
        bytes: &AddressBytes,
        pin: &SafeLengths,
        mode: ReadMode,
    ) -> Result<Option<(OutputType, TypeIndex)>> {
        let output_type = OutputType::from(bytes);
        let hash = AddrHash::from(bytes);
        let stores = self.indexer().stores();
        let Some(type_index) = stores.addr_index(output_type, &hash, mode)? else {
            return Ok(None);
        };
        let bound = pin.lengths().to_type_index(output_type);
        check_bound(pin, type_index, bound)?;
        Ok((type_index < bound).then_some((output_type, type_index)))
    }
}
