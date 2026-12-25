#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::BlockVersion;

/// What a block sets in its version to signal for a deployment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum VersionSignal {
    /// A BIP-9 bit: the version's top three bits are 001 and this bit is 1.
    Bit(u8),
    /// A version number: the version, read as a signed integer, is this number or more, as Bitcoin
    /// Core's `IsSuperMajority` counted it.
    Version(i32),
}

impl BlockVersion {
    /// Whether it signals `signal`.
    pub fn signals(self, signal: VersionSignal) -> bool {
        let version = u32::from(self) as i32;
        match signal {
            VersionSignal::Bit(bit) => {
                bitcoin::block::Version::from_consensus(version).is_signalling_soft_fork(bit)
            }
            VersionSignal::Version(number) => version >= number,
        }
    }
}
