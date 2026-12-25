use derive_more::{Add, AddAssign, From, Into, Sub, SubAssign};

use crate::{Cents, CentsSats, PriceRatio};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "storage")]
use vecdb::Bytes;

/// Raw cents squared (u128) - stores cents² × sats without division.
/// Used for precise accumulation of capitalized cap values: Σ(price² × sats).
/// capitalized_price = capitalized_cap_raw / realized_cap_raw
#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Add,
    AddAssign,
    Sub,
    SubAssign,
    From,
    Into,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[cfg_attr(feature = "storage", derive(Bytes))]
pub struct CentsSquaredSats(u128);

impl CentsSquaredSats {
    #[inline(always)]
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    #[inline(always)]
    pub const fn inner(self) -> u128 {
        self.0
    }

    /// Capitalized cap (price² × sats) = price × (price × sats)
    #[inline(always)]
    pub fn from_price_cents_sats(price: Cents, value: CentsSats) -> Self {
        Self(price.inner() as u128 * value.inner())
    }

    /// The capitalized price (cents per BTC) given the realized cap, rounded to the nearest cent;
    /// undefined (NaN) without cap.
    #[inline(always)]
    pub fn capitalized_price(self, cap: CentsSats) -> Cents {
        let cap = cap.inner();
        if cap == 0 {
            return Cents::NAN;
        }
        Cents::from((self.0 + cap / 2) / cap)
    }

    /// `spot` over the capitalized price given the realized cap, that price not rounded first;
    /// undefined (NaN) without cap.
    #[inline(always)]
    pub fn spot_ratio(self, cap: CentsSats, spot: Cents) -> PriceRatio {
        PriceRatio::from(f64::from(spot) * cap.inner() as f64 / self.0 as f64)
    }
}

crate::impl_int_format!(CentsSquaredSats);
