//! The functions that derive a series from two stored ones, written once for every cohort that
//! publishes them: creation cohorts, holder groups and the groups' weighted coins. Each takes the
//! block first, as a lazy view's compute does.

use bitview_primitives::{Cents, CentsSigned, Height, Sats};

/// Profit minus loss: net profit and loss, of the unrealized sides or of the realized running
/// totals.
pub fn net_pnl(_: Height, profit: Cents, loss: Cents) -> CentsSigned {
    CentsSigned::from_difference(profit, loss)
}

/// Profit plus loss: gross profit and loss, of the same sides.
pub fn gross_pnl(_: Height, profit: Cents, loss: Cents) -> Cents {
    profit + loss
}

/// What `part` leaves of `whole`: the other side of a split whose sides add up to `whole` (supply
/// in loss beside supply in profit, volume spent at a loss beside at a profit).
pub fn remainder(_: Height, whole: Sats, part: Sats) -> Sats {
    whole - part
}
