use bitview_primitives::{Cents, CentsSats, Height, OutputType, Sats};
use bitview_plugin_indexer::genesis_output;

use crate::{
    addr::{Calendar, FundedAddressData, MemberState},
    state::{AddrMove, AddrPlace, CohortSink},
};

/// What happens to an address within a block.
#[derive(Clone, Copy)]
pub(crate) enum AddrEvent {
    /// It is paid `count` outputs, none of its own spent between them.
    Receive { value: Sats, count: u32 },
    /// It spends an output created in block `created`; `same_tx`: in the transaction of the spend
    /// before it.
    Spend {
        value: Sats,
        created: Height,
        same_tx: bool,
    },
    /// It is paid by a BIP30 duplicate coinbase, whose output replaces the same unspent one of
    /// block `created`: the address holds as if it never received that one.
    Overwrite { value: Sats, created: Height },
}

/// The block an address's events are in, and what every address of its type shares there.
pub(crate) struct EventContext<'a> {
    pub output_type: OutputType,
    pub calendar: Calendar<'a>,
    /// Each block's price, from the first to this one at least.
    pub prices: &'a [Cents],
}

/// Applies a block's `events` to one address, in the chain's order: transaction by transaction,
/// each one's inputs before its outputs. An input counts by what its address held, and had done,
/// just before the transaction that spends it: a transaction's inputs have no order of their own. An
/// output counts by the address just before it. What the block changes is where the address stood
/// when the block began against where it ends, so one that spends everything and is paid again was
/// never empty.
pub(crate) fn apply_events(
    addr: &mut FundedAddressData,
    tx_count: u32,
    events: &[AddrEvent],
    context: &EventContext<'_>,
    mut member: Option<&mut MemberState>,
    cohorts: &mut impl CohortSink,
) {
    addr.tx_count += tx_count;
    let &EventContext {
        output_type,
        ref calendar,
        prices,
    } = context;
    let height = calendar.height;
    // The genesis output never enters the UTXO set: its address is seen and paid nothing. Only the
    // address API adds the output back (`Query::addr`).
    if genesis_output(height).is_some() {
        return;
    }
    let price = prices[usize::from(height)];
    let before = *addr;
    let mut before_tx = before;
    let (mut received, mut spent) = (false, false);
    for &event in events {
        match event {
            AddrEvent::Receive { value, count } => {
                received = true;
                if let Some(member) = &mut member {
                    member.on_receive(addr, output_type, value, count);
                }
                if !addr.is_funded() {
                    addr.last_signed = height;
                }
                addr.receive_outputs(value, price, count);
            }
            AddrEvent::Spend {
                value,
                created,
                same_tx,
            } => {
                spent = true;
                if !same_tx {
                    before_tx = *addr;
                }
                if let Some(member) = &mut member {
                    member.on_spend(&before_tx, output_type);
                }
                let cost = addr.send(value, prices[usize::from(created)]);
                cohorts.spent(before_tx.balance().into(), value, price, cost);
                addr.last_signed = height;
            }
            AddrEvent::Overwrite { value, created } => {
                received = true;
                addr.forget_output(value, prices[usize::from(created)]);
                if let Some(member) = &mut member {
                    member.on_receive(addr, output_type, value, 1);
                    // The forgotten output takes its own value back out.
                    member.flows.inflow -= value;
                }
                addr.receive_outputs(value, price, 1);
            }
        }
    }
    debug_assert!(
        addr.is_funded() || addr.realized_cap_raw() == CentsSats::ZERO,
        "an emptied address costs nothing"
    );
    if let Some(member) = member {
        member.on_block(&before, addr, output_type, received, spent, calendar);
    }
    let place = |addr: &FundedAddressData| {
        addr.is_funded().then(|| AddrPlace::of(addr, output_type))
    };
    cohorts.moved(AddrMove {
        from: place(&before),
        to: place(addr),
    });
}
