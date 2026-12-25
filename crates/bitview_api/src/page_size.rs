use std::borrow::Cow;

use derive_more::{Deref, Into};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

use crate::de_plain;

/// How many results one response holds: 1 to `TOP`, 1,000 unless its route says less. Parsing anything else fails,
/// naming the range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deref, Into, Serialize, Deserialize)]
#[serde(try_from = "usize", into = "usize")]
pub struct PageSize<const TOP: usize = 1_000>(usize);

impl<const TOP: usize> PageSize<TOP> {
    pub const MIN: usize = 1;
    pub const MAX: usize = TOP;

    /// For defaults; panics outside the range.
    pub const fn new(size: usize) -> Self {
        assert!(size >= Self::MIN && size <= Self::MAX);
        Self(size)
    }

    /// A URL's page size, in a number's one spelling ([`de_plain`]). Read as a number first, so
    /// that one out of range is refused with the range, not as no number at all.
    pub fn from_url<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::try_from(de_plain::<_, usize>(deserializer)?).map_err(D::Error::custom)
    }
}

impl<const TOP: usize> TryFrom<usize> for PageSize<TOP> {
    type Error = String;

    fn try_from(size: usize) -> Result<Self, Self::Error> {
        if (Self::MIN..=Self::MAX).contains(&size) {
            Ok(Self(size))
        } else {
            Err(format!(
                "{size} is out of range, expected {} to {}",
                Self::MIN,
                Self::MAX
            ))
        }
    }
}

impl<const TOP: usize> JsonSchema for PageSize<TOP> {
    fn schema_name() -> Cow<'static, str> {
        "PageSize".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "integer",
            "format": "uint",
            "minimum": Self::MIN,
            "maximum": Self::MAX,
        })
    }

    /// A bounded integer, not a type of its own: clients take a plain number.
    fn inline_schema() -> bool {
        true
    }
}
