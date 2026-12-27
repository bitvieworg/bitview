use std::fmt;

use bitview_primitives::Txid;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de::Error};

use crate::deser::plain_number;

/// A payment of the queue, by its number there or its transaction ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
#[schemars(example = 0)]
pub enum NumberOrTxid {
    Number(u32),
    Txid(Txid),
}

impl fmt::Display for NumberOrTxid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Txid(txid) => txid.fmt(f),
        }
    }
}

impl<'de> Deserialize<'de> for NumberOrTxid {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let number = || plain_number(&text).map(Self::Number);
        let wrong = || D::Error::custom(format!("expected a number or a transaction ID, got `{text}`"));
        text.parse().map(Self::Txid).ok().or_else(number).ok_or_else(wrong)
    }
}
