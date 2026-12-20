use derive_more::From;
use vecdb::Formattable;

use crate::{Bitcoin as FloatBitcoin, Sats};

/// A bitcoin amount held as its satoshis, for the BTC views of block amounts and their sums: written
/// from the integer, so every satoshi shows. An `f64` keeps 1-sat steps only below 2^26 BTC, which
/// cumulative and window sums pass.
///
/// Named `Bitcoin` (crate-wide `ExactBitcoin`) because a series' short type name is its value type on the
/// wire: to clients it is the `f64`-held [`FloatBitcoin`], same schema and nullability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, From)]
pub struct Bitcoin(Sats);

impl From<Bitcoin> for f64 {
    /// The `f64` amount [`FloatBitcoin`] holds, for computing.
    #[inline]
    fn from(value: Bitcoin) -> Self {
        f64::from(FloatBitcoin::from(value.0))
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for Bitcoin {
    fn inline_schema() -> bool {
        FloatBitcoin::inline_schema()
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        FloatBitcoin::schema_name()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        FloatBitcoin::schema_id()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        FloatBitcoin::json_schema(generator)
    }
}

impl Formattable for Bitcoin {
    /// Never undefined, but one value type with [`FloatBitcoin`], which can be (NaN).
    const UNDEFINED: bool = true;

    /// A decimal with a fraction, `.0` for a whole amount, as [`FloatBitcoin`] writes one.
    fn write_to(&self, buf: &mut Vec<u8>) {
        vecdb::write_fixed_8(u64::from(self.0), buf);
    }

    const NUMBER: bool = true;
    /// Past 2^53 sats (~90M BTC, which cumulative and rolling sums pass): charged on every value.
    const DECIMAL_F64: bool = true;

    /// The decimal it writes, as parsing it gives: one correctly rounded division while the
    /// sats are exact in an f64, else the written decimal parsed.
    fn to_f64(&self) -> f64 {
        let sats = u64::from(self.0);
        if sats < 1 << f64::MANTISSA_DIGITS {
            return sats as f64 / 100_000_000.0;
        }
        let mut decimal = Vec::with_capacity(24);
        vecdb::write_fixed_8(sats, &mut decimal);
        std::str::from_utf8(&decimal)
            .ok()
            .and_then(|decimal| decimal.parse().ok())
            .expect("write_fixed_8 writes a decimal")
    }
}
