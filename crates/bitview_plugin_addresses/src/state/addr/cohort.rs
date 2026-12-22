use bitview_cohort::{AddressTypeId, AmountRange, AmountRangeId};
use bitview_primitives::{Cents, CentsSats, Height, Sats};

use super::super::{AddrMove, AddrPlace, BalanceTables, CohortState, MinimalRealizedState};

/// Mutable state for one address balance cohort.
#[derive(Default)]
pub struct AddrCohortState {
    pub addr_count: u64,
    pub inner: CohortState<MinimalRealizedState, ()>,
    /// The band's exposed addresses and the bitcoin they hold.
    pub exposed_count: u64,
    pub exposed_supply: Sats,
}

impl AddrCohortState {
    /// An address joins the band, or is counted again as the block leaves it.
    #[inline]
    pub(crate) fn add(&mut self, addr: &AddrPlace) {
        self.addr_count += 1;
        self.inner.increment_addr(&addr.supply(), addr.cost);
        if addr.exposed {
            self.exposed_count += 1;
            self.exposed_supply += Sats::from(addr.balance);
        }
    }

    /// Takes out an address as the block found it.
    #[inline]
    pub(crate) fn remove(&mut self, addr: &AddrPlace) {
        self.addr_count -= 1;
        self.inner.decrement_addr(&addr.supply(), addr.cost);
        if addr.exposed {
            self.exposed_count -= 1;
            self.exposed_supply -= Sats::from(addr.balance);
        }
    }
}

/// Where a block's addresses put what they change in the balance bands and tables. Implemented by
/// [`CohortLog`] (block by block), the partition-major bulk accumulator, and `Option<S>` (with
/// `None` for P2A, which has no analytics cohort).
pub(crate) trait CohortSink {
    /// An address of band `band` spent an output of `value` that had cost `cost`, at `price`.
    fn spent(&mut self, band: AmountRangeId, value: Sats, price: Cents, cost: CentsSats);
    fn moved(&mut self, address_move: AddrMove);
}

impl<S: CohortSink> CohortSink for Option<S> {
    fn spent(&mut self, band: AmountRangeId, value: Sats, price: Cents, cost: CentsSats) {
        if let Some(sink) = self {
            sink.spent(band, value, price, cost);
        }
    }

    fn moved(&mut self, address_move: AddrMove) {
        if let Some(sink) = self {
            sink.moved(address_move);
        }
    }
}

/// One shard's spends and moved addresses in one block. Shards are processed apart and their logs
/// applied to the shared bands and tables afterwards, which only sum.
#[derive(Default)]
pub struct CohortLog {
    spends: Vec<(AmountRangeId, Sats, Cents, CentsSats)>,
    moves: Vec<AddrMove>,
}

impl CohortLog {
    pub fn with_capacity(addresses: usize, events: usize) -> Self {
        Self {
            spends: Vec::with_capacity(events),
            moves: Vec::with_capacity(addresses),
        }
    }

    pub fn apply_to(
        &self,
        cohorts: &mut AmountRange<AddrCohortState>,
        tables: &mut BalanceTables,
        address_type: AddressTypeId,
        year_starts: &[Height],
    ) {
        for &(band, value, price, cost) in &self.spends {
            band.select_mut(cohorts).inner.spend_addr(value, price, cost);
        }
        for &address_move in &self.moves {
            if let Some(from) = address_move.from {
                from.band().select_mut(cohorts).remove(&from);
            }
            if let Some(to) = address_move.to {
                to.band().select_mut(cohorts).add(&to);
            }
            tables.moved(address_type, address_move, year_starts);
        }
    }
}

impl CohortSink for CohortLog {
    fn spent(&mut self, band: AmountRangeId, value: Sats, price: Cents, cost: CentsSats) {
        self.spends.push((band, value, price, cost));
    }

    fn moved(&mut self, address_move: AddrMove) {
        self.moves.push(address_move);
    }
}
