use std::sync::LazyLock;

use bitview_cohort::{AddressTypeId, AmountRange, AmountRangeId, VintageId};
use bitview_primitives::{CentsSats, Height, OutputType, Sats, SupplyState};
use derive_more::{Add, AddAssign, SubAssign, Sum};

use super::{
    AddrCohortState, ExposedBalances,
    exposed_balances::{BINS, bin_of, edges},
};
use crate::addr::{Calendar, FundedAddressData, MemberState};

/// A funded address in the balance bands and tables: what it holds and what that cost, whether its
/// public key is exposed, and the block it last signed. Bin and vintage year are resolved only
/// where needed.
#[derive(Clone, Copy)]
pub struct AddrPlace {
    pub(super) balance: u64,
    pub(super) cost: CentsSats,
    utxo_count: u32,
    last_signed: Height,
    pub(super) exposed: bool,
}

impl AddrPlace {
    #[inline]
    pub fn of(addr_data: &FundedAddressData, output_type: OutputType) -> Self {
        Self {
            balance: u64::from(addr_data.balance()),
            cost: addr_data.realized_cap_raw(),
            utxo_count: addr_data.utxo_count(),
            last_signed: addr_data.last_signed,
            exposed: addr_data.is_pubkey_exposed(output_type),
        }
    }

    #[inline]
    pub(crate) fn band(&self) -> AmountRangeId {
        Sats::from(self.balance).into()
    }

    #[inline]
    pub(super) fn supply(&self) -> SupplyState {
        SupplyState {
            utxo_count: u64::from(self.utxo_count),
            value: Sats::from(self.balance),
        }
    }

    #[inline]
    fn held(&self) -> Held {
        Held {
            count: 1,
            supply: self.balance,
            outputs: u64::from(self.utxo_count),
        }
    }
}

/// A funded address's place before and after a block; none on a side where it isn't funded.
#[derive(Clone, Copy)]
pub struct AddrMove {
    pub from: Option<AddrPlace>,
    pub to: Option<AddrPlace>,
}

const TYPES: usize = AddressTypeId::ALL.len();
const YEARS: usize = VintageId::ALL.len();
/// Balance bins of the breakdown: the zero balance, then 16 a decade, each four of the exposed
/// balances' bins.
pub const BREAKDOWN_BINS: usize = 1 + BINS.div_ceil(4);
const CELLS: usize = TYPES * 2 * YEARS * BREAKDOWN_BINS;
/// The slot after the cells: the funded addresses in no cell (last signed past Vintage's years),
/// kept so the cells and it make every funded address, as debug builds check at each block.
/// Neither saved nor listed; readers' copies loaded from disk hold zero there, never read.
const OUTSIDE: usize = CELLS;

/// The breakdown's served edges: zero, then every fourth of the exposed balances' edges, each
/// once.
static SERVED_EDGES: LazyLock<Vec<u64>> = LazyLock::new(|| {
    let mut served: Vec<u64> = std::iter::once(0)
        .chain(edges().iter().step_by(4).copied())
        .collect();
    served.dedup();
    served
});

/// The served bin of a stored one: the index of its lowest balance in the served edges.
fn served_bin(bin: usize) -> u16 {
    let lowest = bin.checked_sub(1).map_or(0, |i| edges()[4 * i]);
    SERVED_EDGES.partition_point(|&edge| edge < lowest) as u16
}

/// Funded addresses, the satoshis and the unspent outputs they hold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Add, AddAssign, SubAssign, Sum)]
pub struct Held {
    pub count: u64,
    pub supply: u64,
    pub outputs: u64,
}

/// A cell's values as saved.
const HELD_VALUES: usize = 3;

impl Held {
    /// What every funded address holds: the counters of all of them, and the bands' outputs.
    pub(crate) fn by_all(all: &MemberState, bands: &AmountRange<AddrCohortState>) -> Self {
        Self {
            count: all.funded,
            supply: u64::from(all.supply),
            outputs: bands.iter().map(|band| band.inner.supply.utxo_count).sum(),
        }
    }
}

/// Every funded address by type, exposure, the calendar year it last signed and balance bin: what
/// each cell's hold. Updated per address and block, like [`ExposedBalances`].
#[derive(Clone)]
pub struct Breakdown(Box<[Held]>);

impl Default for Breakdown {
    fn default() -> Self {
        Self(vec![Held::default(); CELLS + 1].into())
    }
}

/// A breakdown cell holding addresses.
#[derive(Clone, Copy)]
pub struct BreakdownCell {
    pub address_type: AddressTypeId,
    pub exposed: bool,
    pub last_signed_year: u16,
    /// Index into [`Breakdown::edges`]: balances from that edge up to, not including, the next.
    pub bin: u16,
    pub count: u64,
    pub supply: Sats,
    pub outputs: u64,
}

impl Breakdown {
    #[inline]
    fn cell(address_type: AddressTypeId, place: AddrPlace, year: usize) -> usize {
        let bin = if place.balance == 0 {
            0
        } else {
            1 + usize::from(bin_of(place.balance)) / 4
        };
        if year < YEARS {
            ((address_type.index() * 2 + usize::from(place.exposed)) * YEARS + year)
                * BREAKDOWN_BINS
                + bin
        } else {
            OUTSIDE
        }
    }

    #[inline]
    pub(crate) fn add(
        &mut self,
        address_type: AddressTypeId,
        place: AddrPlace,
        calendar: &Calendar<'_>,
    ) {
        self.0[Self::cell(address_type, place, calendar.year_of(place.last_signed))] +=
            place.held();
    }

    #[inline]
    fn moved(
        &mut self,
        address_type: AddressTypeId,
        AddrMove { from, to }: AddrMove,
        year_starts: &[Height],
    ) {
        let cell = |place: AddrPlace| {
            let year = Calendar::year_of_starts(year_starts, place.last_signed);
            Self::cell(address_type, place, year)
        };
        if let Some(from) = from {
            self.0[cell(from)] -= from.held();
        }
        if let Some(to) = to {
            self.0[cell(to)] += to.held();
        }
    }

    /// Merges another partition's breakdown into `self`.
    pub(crate) fn add_assign(&mut self, other: &Self) {
        for (dst, &src) in self.0.iter_mut().zip(&other.0) {
            *dst += src;
        }
    }

    /// What every funded address holds, in the cells and outside them.
    pub(crate) fn total(&self) -> Held {
        self.0.iter().copied().sum()
    }

    /// The slot outside the cells isn't saved: it is what the restored state holds beyond them.
    fn restore_outside(&mut self, all: Held) {
        let cells: Held = self.0[..CELLS].iter().copied().sum();
        debug_assert!(
            cells.count <= all.count && cells.supply <= all.supply && cells.outputs <= all.outputs,
            "the restored breakdown holds {cells:?}, more than the {all:?} of every funded address"
        );
        self.0[OUTSIDE] = Held {
            count: all.count.saturating_sub(cells.count),
            supply: all.supply.saturating_sub(cells.supply),
            outputs: all.outputs.saturating_sub(cells.outputs),
        };
    }

    /// Each bin's lowest balance, then the edge closing the top one, in sats: zero, then from
    /// 1 sat to the 21M BTC cap, each once.
    pub fn edges() -> impl Iterator<Item = Sats> {
        SERVED_EDGES.iter().copied().map(Sats::from)
    }

    /// The cells holding any address, by type, then hidden before exposed, then year, then bin.
    pub fn cells(&self) -> impl Iterator<Item = BreakdownCell> + '_ {
        let cells = self.0[..CELLS].iter().enumerate();
        cells.filter(|(_, held)| held.count != 0).map(|(i, held)| {
            let (rest, bin) = (i / BREAKDOWN_BINS, i % BREAKDOWN_BINS);
            let (rest, year) = (rest / YEARS, rest % YEARS);
            BreakdownCell {
                address_type: AddressTypeId::ALL[rest / 2],
                exposed: rest % 2 == 1,
                last_signed_year: VintageId::FIRST_YEAR + year as u16,
                bin: served_bin(bin),
                count: held.count,
                supply: Sats::from(held.supply),
                outputs: held.outputs,
            }
        })
    }

    fn values(&self) -> impl Iterator<Item = u64> + '_ {
        self.0[..CELLS]
            .iter()
            .flat_map(|held| [held.count, held.supply, held.outputs])
    }

    fn from_values(values: &[u64]) -> Self {
        let (cells, _) = values.as_chunks::<HELD_VALUES>();
        let cells = cells
            .iter()
            .map(|&[count, supply, outputs]| Held { count, supply, outputs });
        Self(cells.chain([Held::default()]).collect())
    }
}

/// The tables every active address updates, saved and published together.
#[derive(Clone, Default)]
pub struct BalanceTables {
    pub exposed: ExposedBalances,
    pub breakdown: Breakdown,
}

/// The tables' values as saved: the exposed balances', then the breakdown's.
pub const TABLE_VALUES: usize = 2 * BINS + HELD_VALUES * CELLS;

impl BalanceTables {
    #[inline]
    pub(crate) fn moved(
        &mut self,
        address_type: AddressTypeId,
        address_move: AddrMove,
        year_starts: &[Height],
    ) {
        self.exposed.moved(address_move);
        self.breakdown.moved(address_type, address_move, year_starts);
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = u64> + '_ {
        self.exposed.values().chain(self.breakdown.values())
    }

    /// Saved tables for readers, who never see the slot outside the cells: it stays empty.
    pub(crate) fn for_readers(values: &[u64; TABLE_VALUES]) -> Self {
        let (exposed, breakdown) = values.split_at(2 * BINS);
        Self {
            exposed: ExposedBalances::from_values(exposed),
            breakdown: Breakdown::from_values(breakdown),
        }
    }

    /// Saved tables to compute on, with the slot outside the cells set from what the restored
    /// state holds in all.
    pub(crate) fn restored(values: &[u64; TABLE_VALUES], all: Held) -> Self {
        let mut tables = Self::for_readers(values);
        tables.breakdown.restore_outside(all);
        tables
    }
}
