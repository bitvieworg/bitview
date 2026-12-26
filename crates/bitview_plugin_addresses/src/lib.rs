#![doc = include_str!("../README.md")]

mod addr;
mod also;
mod balance;
mod block;
mod checkpoint;
mod compute;
mod days;
mod dependencies;
mod exposed;
mod exposure;
mod has;
mod holding;
mod import;
mod room;
mod state;

pub use addr::{AddrStateRead, FundedAddressData};
pub use dependencies::Dependencies;
pub use exposed::{Dependencies as ExposedDependencies, ID as EXPOSED_ID, Vecs as Exposed};
pub use has::HasAddresses;
pub use room::check_room;
pub use state::{BalanceTables, Breakdown};

use std::{hint::black_box, iter};

use bitview_cohort::{AddressType, AmountRangeId};
use bitview_distribution::metrics::{CapitalViews, SupplyViews};
use bitview_distribution::{RealizedCaps, StampedArray, replay::LiveState};
use bitview_plugin::{Plugin, PluginId, PluginStorage};
use bitview_primitives::{Count, TypeIndex};
use bitview_traversable::Traversable;
use bitview_vecs::{CachedSeries, Open, PerBlockCumulativeRolling};
use bitview_primitives::{Height, OutputType, Sats, UNDO_DEPTH, Version};
use rayon::prelude::*;
use vecdb::{Database, ReadMode, ReadableVec, Rw, StorageMode};

use addr::{AddrStateVecs, AddressVecs};
use balance::Balances;
use compute::{AddrReaders, UnpublishedState};
use days::Seen;
use exposure::Exposure;
use holding::AddressesHolding;
use state::AddrStates;

const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("addresses"), Version::new(55));
pub const ID: PluginId = STORAGE.id();
const SAVED_CHECKPOINTS: u16 = UNDO_DEPTH as u16;
const CAP_COUNT: usize = AmountRangeId::ALL.len();

/// P2A has address-state lookups through [`Self::read_state`] but no metrics cohort.
#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE, sheet = Addresses, aliases = exposure::aliases(), retired = addr::retired(), also = also::ALSO)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    live: M::WriteOnly<Option<LiveState<AddrStates>>>,
    unpublished_state: M::WriteOnly<Option<UnpublishedState>>,
    caps: M::WriteOnly<RealizedCaps<CAP_COUNT>>,
    /// The addresses of the day open at the tip.
    open_day: M::WriteOnly<Open<Seen>>,
    /// The balance tables, saved with the caps.
    tables: M::WriteOnly<StampedArray<u64, { state::TABLE_VALUES }>>,
    /// Counts the six kinds of address, P2PK to Taproot. Outputs without an address, such as bare
    /// multisig, are left out, and so are P2A, which anyone can spend, and the first block's, which
    /// can never be spent.
    #[traversable(flatten)]
    all: Box<AddressVecs<M>>,
    /// All addresses together. P2A outputs, which anyone can spend, aren't counted as addresses
    /// here. The genesis output, which Bitcoin Core leaves out of the UTXO set, is in no address.
    #[traversable(group = Held)]
    supply: SupplyViews,
    /// All addresses together. P2A outputs, which anyone can spend, aren't counted as addresses
    /// here, and the genesis output is in no address.
    #[traversable(group = Held)]
    capital: CapitalViews,
    types: Box<AddressType<AddressVecs<M>>>,
    #[traversable(flatten)]
    #[traversable(group = Exposed)]
    exposure: Box<Exposure<M>>,
    balances: Box<Balances<M>>,
    /// Counted by address, not by person: one person can have many addresses, and one address of an
    /// exchange can hold the bitcoin of many people.
    #[traversable(lead = "Addresses from an amount up: how many hold at least that much. Here,", unit = "Addresses.")]
    #[traversable(group = First)]
    holding: Box<AddressesHolding>,
    /// Outputs paying an address that an input of the same transaction spends from, every address
    /// type's together. Pay-to-anchor, which has no address type and which anyone can spend, is left
    /// out.
    #[traversable(
        wrap = "reused/direct",
        rename = "output_count",
        client = "OutputCount",
        lead = "Paid back where it came from: outputs paying back an address being spent."
    )]
    #[traversable(group = Reused)]
    direct_reuse: PerBlockCumulativeRolling<Count, M>,
    /// Persistent per-address state: internal slots, read through [`Vecs::read_state`].
    #[traversable(hidden)]
    state: AddrStateVecs<M>,
}

impl<M: StorageMode> Vecs<M> {
    /// The exposed addresses' supply, in sats.
    pub fn exposed_address_supply(&self) -> &CachedSeries<Sats, M> {
        &self.all.exposed.supply.value.stored
    }

    /// Each balance band after block `height`, from the empty one up: how many addresses are in it, and what they
    /// hold together. `None` without that block.
    pub fn balance_bands(&self, height: Height) -> Option<Vec<(Count, Sats)>> {
        let (zero, bands) = self.balances.bands.split();
        let zero = zero.address_count.stored.collect_one(height).map(|count| (count, Sats::ZERO));
        let bands = bands.into_iter().map(|band| {
            Some((band.address_count.stored.collect_one(height)?, band.supply.total.stored.collect_one(height)?))
        });
        iter::once(zero).chain(bands).collect()
    }

    /// The address state of the latest publication, under its lock: take it before pinning the
    /// lengths, and compare [`AddrStateRead::written`] with the pin's height. `None` while a
    /// catch-up's or a rollback's write holds the lock.
    pub fn read_state(&self, mode: ReadMode) -> Option<AddrStateRead<'_, M>> {
        self.state.read(mode)
    }
}

impl Vecs {
    /// Reads `addresses`' stored data as the next update will, keeping nothing: each once, those of one type side by
    /// side. Nothing writes the state meanwhile: that takes the plugin whole. One whose state isn't written is passed
    /// over, as the index can name an address before this plugin has it; what a written state points to was written
    /// with it, and the update reads it the same way.
    pub fn warm(&self, addresses: &[(OutputType, TypeIndex)]) {
        let readers = AddrReaders::new(&self.state);
        addresses.par_chunks(AddrReaders::LOADED_AT_ONCE).for_each(|addresses| {
            let held: Vec<_> = addresses
                .iter()
                .copied()
                .filter(|&(addr_type, index)| readers.holds(addr_type, index))
                .collect();
            black_box(readers.load(&self.state, &held));
        });
    }
}
