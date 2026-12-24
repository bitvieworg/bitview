use bitview_primitives::PriceRatio;
use bitview_primitives::{CentsSigned, Dollars};
use vecdb::BinaryTransform;

/// A supply's worth at spot over the capitalization that its price spreads over the same supply:
/// spot over that price, whose whole cents don't round it. Undefined unless the capitalization is
/// positive.
pub(super) struct OverCap;

impl<C: Into<f64>> BinaryTransform<Dollars, C, PriceRatio> for OverCap {
    #[inline(always)]
    fn apply(worth: Dollars, cap: C) -> PriceRatio {
        let cap = cap.into();
        if cap > 0.0 {
            PriceRatio::from(cents(worth) / cap)
        } else {
            PriceRatio::NAN
        }
    }
}

/// AVIV NUPL: active capitalization above investor capitalization, as a share of active
/// capitalization (one minus one over AVIV, from the capitalizations themselves). Undefined while
/// active capitalization is zero.
pub(super) struct AvivNupl;

impl<P: From<f64>> BinaryTransform<Dollars, CentsSigned, P> for AvivNupl {
    #[inline(always)]
    fn apply(active_cap: Dollars, investor_cap: CentsSigned) -> P {
        let active_cents = cents(active_cap);
        P::from((active_cents - f64::from(investor_cap)) / active_cents)
    }
}

/// An amount at spot, in the capitalizations' cents.
#[inline(always)]
fn cents(amount: Dollars) -> f64 {
    f64::from(amount) * 100.0
}
