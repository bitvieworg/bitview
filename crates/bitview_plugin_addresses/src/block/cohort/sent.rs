use bitview_cohort::AmountRangeId;
use brk_types::{Cents, CentsSats, OutputType, Sats};

use crate::{
    addr::{AddrPreState, Calendar, FundedAddressData, MemberState},
    state::{AddrPlace, CohortSink},
};

/// Apply one spent input to `addr_data`, updating `cohorts` and `metrics`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_send(
    addr_data: &mut FundedAddressData,
    value: Sats,
    prev_price: Cents,
    is_first_encounter: bool,
    also_received: bool,
    cohorts: &mut impl CohortSink,
    current_price: Cents,
    output_type: OutputType,
    metrics: Option<&mut MemberState>,
    calendar: &Calendar,
) {
    debug_assert!(addr_data.is_funded());
    let pre = AddrPreState::capture(addr_data, output_type);
    let prev_balance = addr_data.balance();
    let will_be_empty = addr_data.utxo_count() == 1;
    let prev_bucket = AmountRangeId::from(prev_balance);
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
    cohorts.moved(
        Some(pre.place(calendar)),
        addr_data
            .is_funded()
            .then(|| AddrPlace::of(addr_data, output_type, calendar)),
    );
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

/// Apply a BIP30-overwritten output removal directly to `addr_data`: the address holds as if it
/// never received it, with no activity, volume or realized profit and loss.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_lost(
    addr_data: &mut FundedAddressData,
    value: Sats,
    creation_price: Cents,
    cohorts: &mut impl CohortSink,
    output_type: OutputType,
    metrics: Option<&mut MemberState>,
    calendar: &Calendar,
) {
    debug_assert!(
        addr_data.utxo_count() > 1,
        "the overwritten output's address also holds the overwriting one"
    );
    let pre = AddrPreState::capture(addr_data, output_type);
    let prev_bucket = AmountRangeId::from(addr_data.balance());
    cohorts.subtract(prev_bucket, addr_data, pre.was_pubkey_exposed);
    addr_data.forget_output(value, creation_price);
    cohorts.add(
        AmountRangeId::from(addr_data.balance()),
        addr_data,
        pre.was_pubkey_exposed,
    );
    cohorts.moved(
        Some(pre.place(calendar)),
        Some(AddrPlace::of(addr_data, output_type, calendar)),
    );
    if let Some(metrics) = metrics {
        metrics.supply -= value;
        metrics.on_output_lost(output_type, addr_data, &pre, calendar);
    }
}
