mod changes;
mod tables;
pub mod exposed;
pub mod history;
pub mod hash_prefix;
pub mod mempool;
pub mod resolve;
pub mod stats;
pub mod txs;
pub mod utxos;

use bitview_api::AddressValidation;
use bitview_primitives::{AddressBytes, OutputType};

use crate::{Error, Result};

pub use history::{ADDRESS_HISTORY_ROWS, AddrHistory, AddrHistoryRange};
pub use mempool::ResolvedAddrMempoolTxs;
pub use txs::{NextAddrTxs, PreparedAddrTxs, ResolvedAddrChainTxs, ResolvedAddrTxs};
pub use utxos::ResolvedAddrUtxos;

/// Parses a client-supplied address: a string that is no address (or one for another
/// network) is invalid input; a valid address of a kind Bitview does not index (a future
/// witness version, say) is an unsupported type.
pub(crate) fn parse_addr(addr: &str) -> Result<AddressBytes> {
    AddressBytes::parse_for_network(addr, bitview_primitives::chain().network).map_err(|error| match error {
        bitview_error::Error::InvalidNetwork => Error::InvalidNetwork,
        bitview_error::Error::WrongAddrType => {
            Error::UnsupportedType(OutputType::UnknownScript.to_string())
        }
        // The reason `/api/v1/validate-address` gives.
        _ => Error::InvalidAddress(
            AddressValidation::from_addr(addr).error.unwrap_or_else(|| "Invalid address".into()),
        ),
    })
}
