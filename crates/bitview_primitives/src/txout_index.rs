use std::ops::Add;

use crate::Vout;
use derive_more::{Deref, DerefMut};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "storage")]
use vecdb::Pco;

/// Index of a transaction output.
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
pub struct TxOutIndex(u64);

impl TxOutIndex {
    pub const ZERO: Self = Self(0);

    pub const COINBASE: Self = Self(u64::MAX);

    pub fn is_coinbase(self) -> bool {
        self == Self::COINBASE
    }
}

crate::impl_integer_index!(TxOutIndex, u64);
crate::impl_index!(pub(crate) TxOutIndex, "txout_index", capacity = 4_700_000_000);

impl Add<Vout> for TxOutIndex {
    type Output = Self;
    fn add(self, rhs: Vout) -> Self::Output {
        Self(self.0 + u64::from(rhs))
    }
}
