use bitview_cohort::AmountRangeId;
use bitview_primitives::{Cents, CentsSats, OutputType, Sats};

use crate::{
    addr::{AddrPreState, Calendar, FundedAddressData, MemberState},
    state::{AddrPlace, CohortSink},
};

/// Whether an address outflow is a spent input or a BIP30-overwritten output removal.
pub(crate) enum OutflowKind {
    Send {
        prev_price: Cents,
        current_price: Cents,
        is_first_encounter: bool,
        also_received: bool,
    },
    /// BIP30-overwritten output removal: the address holds as if it never received it, with no
    /// activity, volume or realized profit and loss.
    Lost { creation_price: Cents },
}

/// Apply a spent input or BIP30-overwritten output removal to `addr_data`, updating `cohorts` and
/// `metrics`.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_outflow(
    addr_data: &mut FundedAddressData,
    value: Sats,
    cohorts: &mut impl CohortSink,
    output_type: OutputType,
    metrics: Option<&mut MemberState>,
    calendar: &Calendar,
    kind: OutflowKind,
) {
    let pre = AddrPreState::capture(addr_data, output_type);
    let prev_bucket = AmountRangeId::from(addr_data.balance());
    match kind {
        OutflowKind::Send {
            prev_price,
            current_price,
            is_first_encounter,
            also_received,
        } => {
            debug_assert!(addr_data.is_funded());
            let will_be_empty = addr_data.utxo_count() == 1;
            let prev_ps = addr_data.send(value, prev_price);
            cohorts.send(
                prev_bucket,
                value,
                current_price,
                prev_ps,
                pre.was_pubkey_exposed,
            );
            addr_data.last_signed = calendar.height;
            let new_bucket = AmountRangeId::from(addr_data.balance());
            let crossing_boundary = prev_bucket != new_bucket;
            if let Some(metrics) = metrics {
                metrics.supply -= value;
                metrics.inputs += 1;
                metrics.on_send_applied(
                    output_type,
                    addr_data,
                    &pre,
                    is_first_encounter,
                    also_received,
                    will_be_empty,
                    calendar,
                );
            }
            // A spend exposes its address: the band counts what it keeps, unless it leaves.
            if !pre.was_pubkey_exposed && !will_be_empty {
                cohorts.expose(prev_bucket, addr_data.balance());
            }
            if will_be_empty || crossing_boundary {
                cohorts.subtract(
                    prev_bucket,
                    addr_data,
                    pre.was_pubkey_exposed || !will_be_empty,
                );
            }
            if will_be_empty {
                // Exact cost basis: an emptied address matches its stored empty form.
                debug_assert_eq!(addr_data.realized_cap_raw(), CentsSats::ZERO);
            } else if crossing_boundary {
                cohorts.add(new_bucket, addr_data, true);
            }
        }
        OutflowKind::Lost { creation_price } => {
            debug_assert!(
                addr_data.utxo_count() > 1,
                "the overwritten output's address also holds the overwriting one"
            );
            cohorts.subtract(prev_bucket, addr_data, pre.was_pubkey_exposed);
            addr_data.forget_output(value, creation_price);
            cohorts.add(
                AmountRangeId::from(addr_data.balance()),
                addr_data,
                pre.was_pubkey_exposed,
            );
            if let Some(metrics) = metrics {
                metrics.supply -= value;
                metrics.on_output_lost(output_type, addr_data, &pre, calendar);
            }
        }
    }
    cohorts.moved(
        Some(pre.place()),
        addr_data
            .is_funded()
            .then(|| AddrPlace::of(addr_data, output_type)),
    );
}
