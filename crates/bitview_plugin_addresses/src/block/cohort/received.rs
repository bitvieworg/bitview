use bitview_cohort::AmountRangeId;
use brk_types::{Cents, OutputType};

use crate::{
    addr::{AddrReceivePreState, AddrReceiveStatus, Calendar, FundedAddressData, MemberState},
    block::ReceivedSummary,
    state::{AddrPlace, CohortSink},
};

/// Apply one address's block receive to `addr_data`, updating `cohorts` and `metrics`.
/// Returns whether the address's public key was already exposed before this block's spends.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_receive(
    addr_data: &mut FundedAddressData,
    status: AddrReceiveStatus,
    recv: &ReceivedSummary,
    cohorts: &mut impl CohortSink,
    price: Cents,
    output_type: OutputType,
    metrics: Option<&mut MemberState>,
    calendar: &Calendar,
) -> bool {
    let pre = AddrReceivePreState::capture(addr_data, output_type);
    // A receive changes no exposure: the block's spends, applied after, do.
    let exposed = pre.was_pubkey_exposed;

    if matches!(status, AddrReceiveStatus::New | AddrReceiveStatus::WasEmpty) {
        addr_data.receive_outputs(recv.total_value, price, recv.output_count);
        // Here, not in the record's conversion from empty: an emptied address may still sit in
        // the cache as a funded record, and the height must not depend on when it flushed.
        addr_data.last_signed = calendar.height;
        cohorts.add(AmountRangeId::from(recv.total_value), addr_data, exposed);
    } else {
        let prev_balance = addr_data.balance();
        let new_balance = prev_balance + recv.total_value;
        let prev_bucket = AmountRangeId::from(prev_balance);
        let new_bucket = AmountRangeId::from(new_balance);

        if prev_bucket != new_bucket {
            cohorts.subtract(prev_bucket, addr_data, exposed);
            addr_data.receive_outputs(recv.total_value, price, recv.output_count);
            cohorts.add(new_bucket, addr_data, exposed);
        } else {
            let cap = addr_data.receive_outputs(recv.total_value, price, recv.output_count);
            cohorts.receive_outputs(
                new_bucket,
                recv.total_value,
                recv.output_count,
                cap,
                exposed,
            );
        }
    }

    if let Some(metrics) = metrics {
        metrics.supply += recv.total_value;
        metrics.outputs += u64::from(recv.output_count);
        metrics.on_receive_applied(output_type, status, addr_data, &pre, recv, calendar);
    }
    cohorts.moved(
        pre.was_funded.then(|| pre.place(calendar)),
        Some(AddrPlace::of(addr_data, output_type, calendar)),
    );
    exposed
}
