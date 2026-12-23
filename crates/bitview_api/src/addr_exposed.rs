use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Whether an address's public key is on show, and the first reason it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct AddressExposed {
    /// `true` when Bitview finds the key shown on the chain or in the mempool. `false` says only
    /// that it isn't in the places Bitview looks: `unchecked` names the others.
    pub exposed: bool,

    /// The first reason that applies, `null` when not exposed.
    pub by: Option<ExposedBy>,

    /// Where the key could be on show without this answer knowing. Empty when `exposed` is `true`
    /// (nothing left to find) and for a `p2a` address (it has no key).
    pub unchecked: Vec<Unchecked>,
}

impl AddressExposed {
    /// Of an address that has no key.
    pub const KEYLESS: Self = Self {
        exposed: false,
        by: None,
        unchecked: Vec::new(),
    };

    pub const fn by(by: ExposedBy) -> Self {
        Self {
            exposed: true,
            by: Some(by),
            unchecked: Vec::new(),
        }
    }

    /// Of an address whose key was found nowhere: `Unchecked`'s places are all still open.
    pub fn hidden() -> Self {
        Self {
            exposed: false,
            by: None,
            unchecked: vec![
                Unchecked::Addresses,
                Unchecked::Outputs,
                Unchecked::Scripts,
                Unchecked::Taproot,
                Unchecked::Mempool,
                Unchecked::Offchain,
            ],
        }
    }
}

/// Why an address's public key is on show, in the order the reasons are tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExposedBy {
    /// Its type holds the key: `p2pk33`, `p2pk65` or `p2tr`.
    Type,
    /// A confirmed transaction spent from it.
    Spent,
    /// A transaction in the mempool spends from it.
    Pending,
    /// Another address of the same key or script shows it.
    Sibling,
}

/// A place an address's public key could be on show that Bitview doesn't look in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Unchecked {
    /// Spends from an address of the same key that can't be worked out from this one: for a
    /// `p2sh` or `p2wsh` address, any other address of its key; for the others, the address of
    /// the key's other encoding (compressed or uncompressed).
    Addresses,
    /// Outputs that list keys: bare multisig and, for a `p2sh` or `p2wsh` address, pay-to-key.
    Outputs,
    /// Scripts other addresses showed when they spent, such as a multisig's or a Lightning
    /// channel's: the key can be one of theirs.
    Scripts,
    /// Taproot addresses and spends that use the same key.
    Taproot,
    /// Transactions that were replaced or dropped before they confirmed, and the keys that waiting
    /// ones hold in their outputs and scripts.
    Mempool,
    /// Outside the chain: an extended public key (xpub) given to an app or a service, a signed
    /// message, the same key spent on another chain, a Lightning node's announcements.
    Offchain,
}
