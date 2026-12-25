use crate::addr::FundedAddressData;
use bitview_primitives::{OutputType, Sats};
use derive_more::AddAssign;

use super::{Calendar, YearSats, delta::ShardDelta};

/// Running counters for one address type; the root sums all types.
#[derive(Default, Clone, Copy, AddAssign)]
pub struct MemberState {
    pub funded: u64,
    pub empty: u64,
    pub supply: Sats,
    /// Per block: outputs the addresses received and inputs they spent.
    pub outputs: u64,
    pub inputs: u64,
    pub activity: BlockActivityCounts,
    pub reused: ReuseState,
    pub respent: ReuseState,
    pub exposed: ReuseState,
    /// Per block, published at the root alone.
    pub flows: ExposureFlows,
    /// The exposed supply by last-signed year.
    pub last_signed: YearSats<u64>,
}

/// Per-block activity counts, reset after every block.
#[derive(Default, Clone, Copy, AddAssign)]
pub struct BlockActivityCounts {
    pub reactivated: u32,
    pub sending: u32,
    pub receiving: u32,
    pub bidirectional: u32,
}

/// Addresses meeting a predicate: receive-based reuse, spend-based respending, or exposure.
#[derive(Default, Clone, Copy, AddAssign)]
pub struct ReuseState {
    pub funded: u64,
    pub total: u64,
    pub supply: Sats,
    /// Per block: outputs and inputs classified by the predicate, and active addresses meeting
    /// it.
    pub output_events: u64,
    pub input_events: u64,
    pub active: u64,
}

/// Per block, what each shard sees of the exposed supply's moves; the rest is in `Outflow`.
#[derive(Default, Clone, Copy, AddAssign)]
pub struct ExposureFlows {
    /// Paid to addresses already exposed, or exposed by an earlier spend in the paying
    /// transaction or before it; a forgotten BIP30 output takes its value back out.
    pub inflow: Sats,
    /// The change in the exposed supply of addresses that never spent, by first-funding year.
    pub never_spent: YearSats<i64>,
}

impl MemberState {
    #[inline]
    pub fn reset_per_block(&mut self) {
        self.outputs = 0;
        self.inputs = 0;
        self.activity = BlockActivityCounts::default();
        self.reused.reset_per_block();
        self.respent.reset_per_block();
        self.exposed.reset_per_block();
        self.flows = ExposureFlows::default();
    }

    /// `count` outputs paid to `addr`, which is as it was just before them.
    #[inline]
    pub fn on_receive(
        &mut self,
        addr: &FundedAddressData,
        output_type: OutputType,
        value: Sats,
        count: u32,
    ) {
        let first = addr.funded_txo_count == 0;
        let count = u64::from(count);
        self.outputs += count;
        self.reused.output_events += count - u64::from(first);
        if addr.is_respent() {
            self.respent.output_events += count;
        }
        if addr.is_pubkey_exposed(output_type) {
            self.exposed.output_events += count;
            self.flows.inflow += value;
        }
    }

    /// An output spent by `addr`, which is as it was just before the spending transaction.
    #[inline]
    pub fn on_spend(&mut self, addr: &FundedAddressData, output_type: OutputType) {
        self.inputs += 1;
        self.reused.input_events += u64::from(addr.is_reused());
        self.respent.input_events += u64::from(addr.is_respent());
        self.exposed.input_events += u64::from(addr.is_pubkey_exposed(output_type));
    }

    /// An address active in the block: `before` it, and `after` all of it.
    #[inline]
    pub fn on_block(
        &mut self,
        before: &FundedAddressData,
        after: &FundedAddressData,
        output_type: OutputType,
        received: bool,
        spent: bool,
        calendar: &Calendar,
    ) {
        let seen = before.funded_txo_count > 0;
        let was_empty = seen && !before.is_funded();
        self.activity.receiving += u32::from(received);
        self.activity.sending += u32::from(spent);
        self.activity.bidirectional += u32::from(received && spent);
        self.activity.reactivated += u32::from(was_empty);
        self.empty += u64::from(!after.is_funded());
        self.empty -= u64::from(was_empty);
        self.funded += u64::from(after.is_funded());
        self.funded -= u64::from(before.is_funded());
        self.supply += after.balance();
        self.supply -= before.balance();
        self.reused
            .on_block(before, after, before.is_reused(), after.is_reused());
        self.respent
            .on_block(before, after, before.is_respent(), after.is_respent());
        // A pay-to-key or Taproot address is exposed from its first output on.
        self.exposed.on_block(
            before,
            after,
            seen && before.is_pubkey_exposed(output_type),
            after.is_pubkey_exposed(output_type),
        );

        // The exposed supply by the year its address last signed, and its part at addresses that
        // never spent: their last-signed height is their first funding.
        let exposed = after.exposed_supply_contribution(output_type);
        if exposed != Sats::ZERO {
            let year = calendar.year_of(after.last_signed);
            self.last_signed.add(year, u64::from(exposed));
            if !after.has_spent() {
                self.flows.never_spent.add(year, u64::from(exposed).cast_signed());
            }
        }
        let exposed = before.exposed_supply_contribution(output_type);
        if exposed != Sats::ZERO {
            let year = calendar.year_of(before.last_signed);
            self.last_signed.subtract(year, u64::from(exposed));
            if !before.has_spent() {
                self.flows
                    .never_spent
                    .subtract(year, u64::from(exposed).cast_signed());
            }
        }
    }
}

impl BlockActivityCounts {
    #[inline(always)]
    pub fn active(&self) -> u32 {
        debug_assert!(self.bidirectional <= self.sending.min(self.receiving));
        self.sending + self.receiving - self.bidirectional
    }
}

impl ReuseState {
    #[inline]
    fn reset_per_block(&mut self) {
        self.output_events = 0;
        self.input_events = 0;
        self.active = 0;
    }

    /// An address active in the block, which met the condition before it or not (`met`) and does
    /// after it or not (`meets`). Once met, it stays met.
    #[inline]
    fn on_block(
        &mut self,
        before: &FundedAddressData,
        after: &FundedAddressData,
        met: bool,
        meets: bool,
    ) {
        if meets {
            self.total += u64::from(!met);
            self.active += 1;
            self.funded += u64::from(after.is_funded());
            self.supply += after.balance();
        }
        if met {
            self.funded -= u64::from(before.is_funded());
            self.supply -= before.balance();
        }
    }
}

/// `ShardDelta` field by field. Every field is named in the pattern, so one added to the struct
/// and not listed here fails to compile, where a forgotten line would leave its counter still.
macro_rules! shard_delta {
    ($name:ident { $($field:ident),+ $(,)? }) => {
        impl ShardDelta for $name {
            #[inline]
            fn add_delta(&mut self, shard: Self, base: Self) {
                let Self { $($field),+ } = self;
                $($field.add_delta(shard.$field, base.$field);)+
            }
        }
    };
}

shard_delta!(MemberState {
    funded, empty, supply, outputs, inputs, activity, reused, respent, exposed, flows, last_signed
});
shard_delta!(BlockActivityCounts { reactivated, sending, receiving, bidirectional });
shard_delta!(ReuseState { funded, total, supply, output_events, input_events, active });
shard_delta!(ExposureFlows { inflow, never_spent });
