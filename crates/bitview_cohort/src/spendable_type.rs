#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use bitview_primitives::OutputType;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::CohortId;

impl SpendableTypeId {
    /// `None` for OP_RETURN, the one type that is unspendable as a whole.
    #[inline]
    pub const fn from_output_type(value: OutputType) -> Option<Self> {
        match value {
            OutputType::P2PK65 | OutputType::P2PK33 => Some(Self::P2PK),
            OutputType::P2PKH => Some(Self::P2PKH),
            OutputType::P2MS => Some(Self::P2MS),
            OutputType::P2SH => Some(Self::P2SH),
            OutputType::P2WPKH => Some(Self::P2WPKH),
            OutputType::P2WSH => Some(Self::P2WSH),
            OutputType::P2TR => Some(Self::P2TR),
            OutputType::P2A => Some(Self::P2A),
            OutputType::EmptyScript => Some(Self::EmptyScript),
            OutputType::UnknownScript => Some(Self::UnknownScript),
            OutputType::OpReturn => None,
        }
    }

    /// The type's member key, the word its series ids build on (`p2pk_output_count`,
    /// `empty_script_output_count`, `empty_script_supply`).
    pub const fn key(self) -> &'static str {
        self.select(&SPENDABLE_TYPE_NAMES).id
    }

    pub const fn cohort(self) -> CohortId {
        CohortId::Type(self)
    }
}

// Spendable output types as analytics count them: P2PK is one type whatever its key's size
// (the indexer stores 33- and 65-byte keys apart).
cohort_table! {
    #[derive(Default, Clone, Debug, Serialize, Deserialize, JsonSchema)]
    #[cfg_attr(feature = "storage", derive(Traversable))]
    pub struct SpendableType<T> as SpendableTypeId;
    choice "Kind of output", opens p2wpkh;
    names SPENDABLE_TYPE_NAMES;

    /// Uses pay-to-public-key outputs, with a 33- or 65-byte key.
    P2PK => pub(crate) p2pk("P2PK", "Pay to Public Key", "Pay-to-public-key (P2PK) outputs, the oldest kind."),
    /// Uses pay-to-public-key-hash outputs.
    P2PKH => pub(crate) p2pkh("P2PKH", "Pay to Public Key Hash", "Pay-to-public-key-hash (P2PKH) outputs: legacy addresses, starting with 1."),
    /// Uses bare pay-to-multisig outputs.
    P2MS => pub(crate) p2ms("P2MS", "Pay to Multisig", bitview_primitives::leads::P2MS_OUTPUTS),
    /// Uses pay-to-script-hash outputs.
    P2SH => pub(crate) p2sh("P2SH", "Pay to Script Hash", "Pay-to-script-hash (P2SH) outputs: addresses starting with 3."),
    /// Uses version-0 pay-to-witness-public-key-hash outputs.
    P2WPKH => pub(crate) p2wpkh("P2WPKH", "Pay to Witness Public Key Hash", "SegWit pay-to-witness-public-key-hash (P2WPKH) outputs: addresses starting with bc1q."),
    /// Uses version-0 pay-to-witness-script-hash outputs.
    P2WSH => pub(crate) p2wsh("P2WSH", "Pay to Witness Script Hash", "SegWit pay-to-witness-script-hash (P2WSH) outputs: long addresses starting with bc1q."),
    /// Uses pay-to-Taproot outputs.
    P2TR => pub(crate) p2tr("P2TR", "Pay to Taproot", "Taproot (P2TR) outputs: addresses starting with bc1p."),
    /// Uses pay-to-Anchor outputs.
    P2A => pub(crate) p2a("P2A", "Pay to Anchor", "Pay-to-anchor (P2A) outputs, which let a transaction's fee be raised later."),
    /// Uses outputs with an empty locking script.
    EmptyScript => pub(crate) empty_script("Empty", "Empty Script", bitview_primitives::leads::EMPTY_SCRIPT_OUTPUTS),
    /// Uses outputs that do not match another recognized locking-script type.
    UnknownScript => pub(crate) unknown_script("Unknown", "Unknown Script", bitview_primitives::leads::UNKNOWN_SCRIPT_OUTPUTS),
}

impl<T> SpendableType<T> {
    /// The member holding `output_type`; P2PK's 33- and 65-byte keys share one.
    pub fn get(&self, output_type: OutputType) -> &T {
        SpendableTypeId::from_output_type(output_type)
            .expect("spendable output type")
            .select(self)
    }

    pub fn get_mut(&mut self, output_type: OutputType) -> &mut T {
        SpendableTypeId::from_output_type(output_type)
            .expect("spendable output type")
            .select_mut(self)
    }

    pub fn iter_typed_mut(&mut self) -> impl Iterator<Item = (SpendableTypeId, &mut T)> {
        SpendableTypeId::ALL.iter().copied().zip(self.iter_mut())
    }
}
