mod address;

use bitview_plugin_indexer::Indexer;
use bitview_primitives::{
    leads, EmptyScriptOutputIndex, OpReturnOutputIndex, P2AAddressIndex, P2MSOutputIndex,
    P2PK33AddressIndex, P2PK65AddressIndex, P2PKHAddressIndex, P2SHAddressIndex, P2TRAddressIndex,
    P2WPKHAddressIndex, P2WSHAddressIndex, UnknownScriptOutputIndex,
};
use bitview_traversable::Traversable;
use bitview_primitives::{P2ABytes, P2PK33Bytes, P2PK65Bytes, P2PKHBytes, P2SHBytes, P2TRBytes, P2WPKHBytes, P2WSHBytes, TxIndex, Version};

use self::address::AddressVecs;
use crate::identity::IdentityVecs;

/// Address types: each address index and its textual address.
#[derive(Clone, Traversable)]
#[traversable(choice = "Kind of address", opens = p2wpkh)]
pub struct Vecs {
    /// P2PK outputs with a 65-byte key (first byte 0x04, 0x06 or 0x07), which need not be a
    /// point on the curve.
    #[traversable(lead = leads::P2PK65_ADDRESSES, choice = "P2PK, 65-byte key")]
    pub p2pk65: AddressVecs<P2PK65AddressIndex, P2PK65Bytes>,
    /// P2PK outputs with a 33-byte key (first byte 0x02 or 0x03), which need not be a point on
    /// the curve.
    #[traversable(lead = leads::P2PK33_ADDRESSES, choice = "P2PK, 33-byte key")]
    pub p2pk33: AddressVecs<P2PK33AddressIndex, P2PK33Bytes>,
    /// Pay-to-public-key-hash outputs.
    #[traversable(lead = leads::P2PKH_ADDRESSES, choice = "P2PKH")]
    pub p2pkh: AddressVecs<P2PKHAddressIndex, P2PKHBytes>,
    /// Pay-to-script-hash outputs.
    #[traversable(lead = leads::P2SH_ADDRESSES, choice = "P2SH")]
    pub p2sh: AddressVecs<P2SHAddressIndex, P2SHBytes>,
    /// Version-0 pay-to-witness-public-key-hash outputs.
    #[traversable(lead = leads::P2WPKH_ADDRESSES, choice = "P2WPKH")]
    pub p2wpkh: AddressVecs<P2WPKHAddressIndex, P2WPKHBytes>,
    /// Version-0 pay-to-witness-script-hash outputs.
    #[traversable(lead = leads::P2WSH_ADDRESSES, choice = "P2WSH")]
    pub p2wsh: AddressVecs<P2WSHAddressIndex, P2WSHBytes>,
    /// Pay-to-Taproot outputs.
    #[traversable(lead = leads::P2TR_ADDRESSES, choice = "P2TR")]
    pub p2tr: AddressVecs<P2TRAddressIndex, P2TRBytes>,
    /// Pay-to-Anchor outputs matching `OP_1 PUSHBYTES_2 0x4e73`.
    #[traversable(lead = leads::P2A_ADDRESSES, choice = "P2A")]
    pub p2a: AddressVecs<P2AAddressIndex, P2ABytes>,
}

/// Output types without an address: each type-specific output index, as an identity series.
#[derive(Clone, Traversable)]
#[traversable(choice = "Kind of output", opens = p2ms)]
pub struct ScriptVecs {
    /// Outputs Bitcoin Core reads as bare multisig.
    /// Zero-based type-specific output index assigned in canonical chain order.
    #[traversable(lead = leads::P2MS_OUTPUTS, choice = "P2MS")]
    pub p2ms: IdentityVecs<P2MSOutputIndex, TxIndex>,
    /// Outputs with an empty locking script.
    /// Zero-based type-specific output index assigned in canonical chain order.
    #[traversable(lead = leads::EMPTY_SCRIPT_OUTPUTS, choice = "Empty")]
    pub empty_script: IdentityVecs<EmptyScriptOutputIndex, TxIndex>,
    /// Outputs not matching another recognized locking-script type.
    /// Zero-based type-specific output index assigned in canonical chain order.
    #[traversable(lead = leads::UNKNOWN_SCRIPT_OUTPUTS, choice = "Unknown")]
    pub unknown_script: IdentityVecs<UnknownScriptOutputIndex, TxIndex>,
    /// Outputs of type `op_return`: `OP_RETURN` and then only pushes, Core's nulldata.
    /// Zero-based type-specific output index assigned in canonical chain order.
    #[traversable(lead = "OP_RETURN outputs, which hold data and can't be spent.", choice = "OP_RETURN")]
    pub op_return: IdentityVecs<OpReturnOutputIndex, TxIndex>,
}

impl Vecs {
    pub fn new(version: Version, indexer: &Indexer) -> Self {
        let addrs = &indexer.vecs().addrs;
        Self {
            p2pk33: AddressVecs::new("p2pk33", version, &addrs.p2pk33.bytes),
            p2pk65: AddressVecs::new("p2pk65", version, &addrs.p2pk65.bytes),
            p2pkh: AddressVecs::new("p2pkh", version, &addrs.p2pkh.bytes),
            p2sh: AddressVecs::new("p2sh", version, &addrs.p2sh.bytes),
            p2tr: AddressVecs::new("p2tr", version, &addrs.p2tr.bytes),
            p2wpkh: AddressVecs::new("p2wpkh", version, &addrs.p2wpkh.bytes),
            p2wsh: AddressVecs::new("p2wsh", version, &addrs.p2wsh.bytes),
            p2a: AddressVecs::new("p2a", version, &addrs.p2a.bytes),
        }
    }
}

impl ScriptVecs {
    pub fn new(version: Version, indexer: &Indexer) -> Self {
        let scripts = &indexer.vecs().scripts;
        Self {
            p2ms: IdentityVecs::new("p2ms_output_index", version, &scripts.p2ms.to_tx_index),
            empty_script: IdentityVecs::new(
                "empty_script_output_index",
                version,
                &scripts.empty_script.to_tx_index,
            ),
            unknown_script: IdentityVecs::new(
                "unknown_script_output_index",
                version,
                &scripts.unknown_script.to_tx_index,
            ),
            op_return: IdentityVecs::new(
                "op_return_output_index",
                version,
                &indexer.vecs().op_return.to_tx_index,
            ),
        }
    }
}
