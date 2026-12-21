use std::ops::Add;

use crate::Vin;
use derive_more::{Deref, DerefMut};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "storage")]
use vecdb::Pco;

/// Index of a transaction input.
#[derive(
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Clone,
    Copy,
    Deref,
    DerefMut,
    Default,
    Serialize,
    Deserialize,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[cfg_attr(feature = "storage", derive(Pco))]
pub struct TxInIndex(u64);

impl TxInIndex {
    /// Sentinel value indicating an unspent output.
    pub const UNSPENT: Self = Self(u64::MAX);

    pub fn new(index: u64) -> Self {
        Self(index)
    }

    pub fn is_unspent(self) -> bool {
        self == Self::UNSPENT
    }
}

crate::impl_integer_index!(TxInIndex, u64);
crate::impl_index!(pub(crate) TxInIndex, "txin_index", capacity = 4_200_000_000);

impl Add<Vin> for TxInIndex {
    type Output = Self;
    fn add(self, rhs: Vin) -> Self::Output {
        Self(self.0 + u64::from(rhs))
    }
}
