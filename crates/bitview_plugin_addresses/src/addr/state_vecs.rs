use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use bitview_primitives::{
    AddrTypeId, ByAddrType, ExtendedEmptyAddressIndex, FundedAddressIndex, TypeIndex,
};
use crate::addr::{
    AddressState, DecodedAddrState, EmptyAddressData, FundedAddressData, FundedAddressDataCompact,
};
use bitview_traversable::{IndexMap, Traversable, TreeNode};
use brk_error::{Error, OptionData, Result};
use brk_types::{Height, OutputType, Version};
use parking_lot::{RwLock, RwLockReadGuard};
use rayon::{join, prelude::*};
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{
    AnyExportableVec, AnyStoredVec, AnyVec, BytesVec, Database, ImportOptions, ImportableVec,
    MutableVec, OverflowVec, OverflowVecValue, ReadOnlyClone, ReadableVec, Ro, Rw, Stamp,
    StorageMode, VecIndex, WritableVec,
};

use super::SourcedAddrData;

mod stable;
mod updates;

pub use stable::{Changed, Stable};
use updates::{AddrUpdates, SidecarPushes};

use crate::SAVED_CHECKPOINTS;
const FUNDED_DATA_VERSION: Version = Version::new(3);
/// Longest a reader waits for the state's lock: a publication holds it a few milliseconds, so a
/// reader arriving as a block publishes always gets in (with room for a loaded machine); a
/// catch-up's or a rollback's write holds it longer.
const STABLE_READ_WAIT: Duration = Duration::from_millis(1_000);

/// One completed partition's final address state in ascending `type_index` order, with
/// partition-local funded and extended-empty sidecar indices ready to be rebased on write.
pub(crate) struct BulkPartitionState {
    pub primaries: Vec<AddressState>,
    pub funded: Vec<FundedAddressData>,
    pub extended_empty: Vec<EmptyAddressData>,
}

macro_rules! addr_state_vecs {
    ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
        /// Persistent state for every address.
        ///
        /// Each address type has one four-byte primary vector. Funded addresses and
        /// empty addresses whose lifetime totals do not fit inline point into the two
        /// shared sidecars. Readers outside the crate go through [`AddrStateRead`]: the vectors
        /// are rewritten in place without excluding direct reads (`with_unread_updates`).
        pub struct AddrStateVecs<M: StorageMode = Rw> {
            $(
                pub(crate) $field: M::Stored<MutableVec<BytesVec<$index, AddressState>>>,
            )+
            pub(crate) funded: M::Stored<OverflowVec<FundedAddressIndex, FundedAddressData>>,
            pub(crate) extended_empty:
                M::Stored<OverflowVec<ExtendedEmptyAddressIndex, EmptyAddressData>>,
            /// The length these vectors read through and the addresses the publication changed,
            /// locked while they change (publication, rollback, reset) so a reader's state and
            /// sidecar record come from one save. They change in place, unlike the append-only
            /// rest; an update publishes its changed addresses with its lengths and writes them
            /// after, so a reader taking this lock before its pin reads that publication's state
            /// whenever the length is the pin's.
            stable: Arc<RwLock<Stable>>,
        }

        impl ReadOnlyClone for AddrStateVecs {
            type ReadOnly = AddrStateVecs<Ro>;

            fn read_only_clone(&self) -> Self::ReadOnly {
                AddrStateVecs {
                    $($field: self.$field.read_only_clone(),)+
                    funded: self.funded.read_only_clone(),
                    extended_empty: self.extended_empty.read_only_clone(),
                    stable: Arc::clone(&self.stable),
                }
            }
        }

        impl AddrStateVecs {
            pub fn import(db: &Database, version: Version) -> Result<Self> {
                let options = |name, version| {
                    let options = ImportOptions::new(db, name, version)
                        .with_saved_stamped_changes(SAVED_CHECKPOINTS);
                    // SAFETY: readers outside the crate (`AddrStateRead`) hold `stable` and read
                    // one value at a time. Every write excludes them through `stable` but the one
                    // after an update's publication, which rewrites only changed addresses'
                    // values, served from `stable` instead. Compute-side readers end before any
                    // write.
                    unsafe { options.with_unread_updates() }
                };
                let vecs = Self {
                    $($field: MutableVec::import_with(options("address_state", version))?,)+
                    funded: OverflowVec::import_with(options(
                        "funded_address_data",
                        version + FUNDED_DATA_VERSION,
                    ))?,
                    extended_empty: OverflowVec::import_with(options(
                        "extended_empty_address_data",
                        version,
                    ))?,
                    stable: Arc::default(),
                };
                vecs.stable.write().written = Some(vecs.min_stamped_len());
                Ok(vecs)
            }

            fn stamped_lens(&self) -> impl Iterator<Item = Height> {
                [$(self.$field.stamp(),)+ self.funded.stamp(), self.extended_empty.stamp()]
                    .into_iter()
                    .map(|stamp| Height::from(stamp).incremented())
            }

            /// The length [`Self::rollback_before`] restores for `stamp`, if every vector lands
            /// there.
            pub fn rollback_landing(&self, stamp: Stamp) -> Result<Option<Height>> {
                let landings = [
                    $(self.$field.rollback_landing(stamp)?,)+
                    self.funded.rollback_landing(stamp)?,
                    self.extended_empty.rollback_landing(stamp)?,
                ];
                Ok(landings[0]
                    .filter(|landing| landings.iter().all(|other| *other == Some(*landing)))
                    .map(|landing| Height::from(landing).incremented()))
            }

            /// Rolls back below `stamp`. The restored values sit in the write buffers until the
            /// next write: callers hold the state's lock with its length unset.
            pub fn rollback_before(&mut self, stamp: Stamp) -> Result<Vec<Stamp>> {
                Ok(vec![
                    $(self.$field.rollback_before(stamp)?,)+
                    self.funded.rollback_before(stamp)?,
                    self.extended_empty.rollback_before(stamp)?,
                ])
            }

            /// Drops staged changes that were never written.
            pub fn reset_unsaved(&mut self) {
                $(self.$field.reset_unsaved();)+
                self.funded.reset_unsaved();
                self.extended_empty.reset_unsaved();
            }

            pub fn reset(&mut self) -> Result<()> {
                let stable = Arc::clone(&self.stable);
                let mut stable = stable.write();
                *stable = Stable {
                    written: Some(Height::ZERO),
                    ..Stable::default()
                };
                $(self.$field.reset()?;)+
                self.funded.reset()?;
                self.extended_empty.reset()?;
                Ok(())
            }

            pub fn par_iter_mut(
                &mut self,
            ) -> impl ParallelIterator<Item = &mut dyn AnyStoredVec> {
                [
                    $(&mut self.$field as &mut dyn AnyStoredVec,)+
                    &mut self.funded as &mut dyn AnyStoredVec,
                    &mut self.extended_empty as &mut dyn AnyStoredVec,
                ]
                .into_par_iter()
            }

            /// Each type's vector is its own: they update side by side on the pool.
            fn update_primaries(
                &mut self,
                updates: ByAddrType<Vec<(TypeIndex, AddressState)>>,
            ) -> Result<()> {
                let ByAddrType { $($field),+ } = updates;
                let mut results = ByAddrType::<Result<()>>::from_fn(|_| Ok(()));
                rayon::scope(|scope| {
                    $(
                        let vec = &mut self.$field;
                        let result = &mut results.$field;
                        scope.spawn(move |_| *result = Self::update_primary(vec, $field));
                    )+
                });
                results.into_iter().try_for_each(|(_, result)| result)
            }

            /// Reserves region capacity ahead of a from-zero sequential bulk fill.
            pub(crate) fn reserve_bulk(
                &mut self,
                totals: &ByAddrType<usize>,
                estimated_funded: usize,
            ) -> Result<()> {
                debug_assert_eq!(self.funded.len(), 0);
                debug_assert_eq!(self.extended_empty.len(), 0);
                if estimated_funded > 0 {
                    self.funded.region().reserve_capacity(
                        estimated_funded * size_of::<FundedAddressDataCompact>() + 4096,
                    )?;
                }
                $(
                    debug_assert_eq!(self.$field.len(), 0);
                    if totals.$field > 0 {
                        self.$field.region().reserve_capacity(
                            totals.$field * size_of::<AddressState>() + 4096,
                        )?;
                    }
                )+
                Ok(())
            }

            /// Appends one wave of completed partitions in ascending `type_index` order, rebasing
            /// their local funded/extended-empty indices onto the shared sidecars and flushing
            /// each partition unstamped so dense tip waves never buffer multiple partitions in RAM.
            pub(crate) fn write_bulk_partitions(
                &mut self,
                id: AddrTypeId,
                parts: Vec<BulkPartitionState>,
            ) -> Result<()> {
                for mut part in parts {
                    let funded_base = self.funded.len();
                    let ext_base = self.extended_empty.len();
                    let had_funded = !part.funded.is_empty();
                    let had_ext = !part.extended_empty.is_empty();
                    for data in part.funded {
                        self.funded.push(data);
                    }
                    for data in part.extended_empty {
                        self.extended_empty.push(data);
                    }
                    for state in &mut part.primaries {
                        match state.decode() {
                            DecodedAddrState::Funded(local) => {
                                *state = AddressState::from_funded(FundedAddressIndex::from(
                                    funded_base + usize::from(local),
                                ));
                            }
                            DecodedAddrState::ExtendedEmpty(local) => {
                                *state = AddressState::from_extended_empty(
                                    ExtendedEmptyAddressIndex::from(ext_base + usize::from(local)),
                                );
                            }
                            DecodedAddrState::Empty(_) => {}
                        }
                    }
                    match id {
                        $(AddrTypeId::$variant => {
                            self.$field.extend(part.primaries);
                            self.$field.write()?;
                        })+
                    }
                    if had_funded {
                        self.funded.write()?;
                    }
                    if had_ext {
                        self.extended_empty.write()?;
                    }
                }
                Ok(())
            }
        }

        impl<M: StorageMode> AddrStateVecs<M> {
            /// An address's primary record, as last written: callers hold `stable`.
            fn primary(&self, addr_type: OutputType, type_index: TypeIndex) -> Result<AddressState> {
                match addr_type {
                    $(OutputType::$variant => self.$field.collect_one(type_index.into()),)+
                    _ => None,
                }
                .ok_or_else(|| Error::UnsupportedType(addr_type.to_string()))
            }
        }

        impl AddrStateVecs<Ro> {
            /// Non-blocking residency-guarded [`Self::primary`]: returns `None` if a lock is
            /// contended or the record's VM page is not resident.
            fn try_primary_resident(
                &self,
                addr_type: OutputType,
                type_index: TypeIndex,
            ) -> Option<Result<AddressState>> {
                let index = usize::from(type_index);
                let state = match addr_type {
                    $(OutputType::$variant => self.$field.try_collect_one_resident_at(index)?,)+
                    _ => None,
                };
                Some(state.ok_or_else(|| Error::UnsupportedType(addr_type.to_string())))
            }
        }
    };
}

bitview_primitives::with_address_storage_types!(addr_state_vecs);

impl AddrStateVecs {
    pub fn min_stamped_len(&self) -> Height {
        self.stamped_lens().min().unwrap()
    }

    pub fn max_stamped_len(&self) -> Height {
        self.stamped_lens().max().unwrap()
    }

    pub fn apply_updates(
        &mut self,
        cache: &mut [ByAddrType<FxHashMap<TypeIndex, SourcedAddrData>>],
        changed: Option<&mut Changed>,
    ) -> Result<()> {
        let started = Instant::now();
        let AddrUpdates {
            mut primaries,
            funded_updates,
            funded_pushes,
            mut funded_deletes,
            extended_updates,
            extended_pushes,
            mut extended_deletes,
        } = AddrUpdates::stage(cache, changed);

        // In index order, not the cache's: each delete reads its record and marks a hole.
        funded_deletes.sort_unstable();
        extended_deletes.sort_unstable();
        self.funded.delete_many(funded_deletes);
        self.extended_empty.delete_many(extended_deletes);

        let funded_vec = &mut self.funded;
        let extended_empty_vec = &mut self.extended_empty;
        let (funded_result, extended_empty_result) = join(
            || funded_vec.update_many(funded_updates),
            || extended_empty_vec.update_many(extended_updates),
        );
        funded_result?;
        extended_empty_result?;

        Self::insert_sidecar(
            &mut self.funded,
            funded_pushes,
            &mut primaries,
            AddressState::from_funded,
        );
        Self::insert_sidecar(
            &mut self.extended_empty,
            extended_pushes,
            &mut primaries,
            AddressState::from_extended_empty,
        );
        self.update_primaries(primaries)?;
        info!("Updated address state in {:.2?}", started.elapsed());
        Ok(())
    }

    fn insert_sidecar<I, T>(
        sidecar: &mut OverflowVec<I, T>,
        pushes: SidecarPushes<T>,
        primaries: &mut ByAddrType<Vec<(TypeIndex, AddressState)>>,
        to_state: fn(I) -> AddressState,
    ) where
        I: VecIndex,
        T: OverflowVecValue,
    {
        let indices = sidecar.fill_holes_or_push_many(pushes.values);
        for ((addr_type, type_index), index) in pushes.addresses.into_iter().zip(indices) {
            primaries
                .get_mut_unwrap(addr_type)
                .push((type_index, to_state(index)));
        }
    }

    fn update_primary<I: VecIndex>(
        vec: &mut MutableVec<BytesVec<I, AddressState>>,
        mut updates: Vec<(TypeIndex, AddressState)>,
    ) -> Result<()> {
        updates.sort_unstable_by_key(|(type_index, _)| *type_index);
        debug_assert!(
            updates.windows(2).all(|pair| pair[0].0 != pair[1].0),
            "an address type must have only one final state"
        );

        let len = vec.len();
        let pushed_start =
            updates.partition_point(|(type_index, _)| usize::from(*type_index) < len);
        let mut updates = updates.into_iter();
        vec.update_many(
            updates
                .by_ref()
                .take(pushed_start)
                .map(|(type_index, state)| (I::from(usize::from(type_index)), state)),
        )?;

        vec.extend(updates.enumerate().map(|(offset, (type_index, state))| {
            debug_assert_eq!(usize::from(type_index), len + offset);
            state
        }));
        Ok(())
    }
}

/// Internal storage, served through [`AddrStateRead`]: no series, and no traversal reaches its
/// vectors (exports read them without the state's lock).
impl<M: StorageMode> Traversable for AddrStateVecs<M> {
    fn to_tree_node(&self) -> TreeNode {
        TreeNode::branch(IndexMap::new())
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        std::iter::empty()
    }
}

impl<M: StorageMode> AddrStateVecs<M> {
    /// Keeps the state and its sidecars from changing while a reader pairs them; holds the
    /// length they read through. Waits out a publication (a few milliseconds), not a write
    /// under the lock (a catch-up's or a rollback's): `None` then.
    pub fn read(&self) -> Option<AddrStateRead<'_, M>> {
        Some(AddrStateRead {
            vecs: self,
            stable: self.stable.try_read_for(STABLE_READ_WAIT)?,
        })
    }

    /// Non-blocking [`Self::read`]: returns `None` immediately when a writer holds the lock.
    pub(crate) fn try_read(&self) -> Option<AddrStateRead<'_, M>> {
        Some(AddrStateRead {
            vecs: self,
            stable: self.stable.try_read()?,
        })
    }

    /// The lock a save holds over these vectors, with the length they read through.
    pub(crate) fn stable(&self) -> Arc<RwLock<Stable>> {
        Arc::clone(&self.stable)
    }
}

/// The address state under its read lock: the state and its sidecars stay as one save left
/// them while it lives.
pub struct AddrStateRead<'a, M: StorageMode> {
    vecs: &'a AddrStateVecs<M>,
    stable: RwLockReadGuard<'a, Stable>,
}

impl<M: StorageMode> AddrStateRead<'_, M> {
    /// The length the state reads through: none while a rollback's restored values or a failed
    /// write are not written.
    pub fn written(&self) -> Option<Height> {
        self.stable.written
    }

    /// The balance tables at [`Self::written`]: none while a write under the lock leaves them
    /// unset. Readable after this read is let go.
    pub fn tables(&self) -> Option<Arc<crate::state::BalanceTables>> {
        self.stable.tables.clone()
    }

    fn changed(
        &self,
        addr_type: OutputType,
        type_index: TypeIndex,
    ) -> Option<(FundedAddressData, bool)> {
        self.stable
            .changed
            .as_ref()
            .and_then(|changed| changed.get(addr_type, type_index))
            .copied()
    }

    /// An address's data and whether it is funded, in the publication this read belongs to.
    pub fn addr_data(
        &self,
        addr_type: OutputType,
        type_index: TypeIndex,
    ) -> Result<(FundedAddressData, bool)> {
        if let Some(changed) = self.changed(addr_type, type_index) {
            return Ok(changed);
        }
        self.stored_addr_data(addr_type, type_index)
    }

    /// An address's data and whether it is funded, as stored: without the publication's
    /// changes, which [`Self::addr_data`] adds.
    pub(crate) fn stored_addr_data(
        &self,
        addr_type: OutputType,
        type_index: TypeIndex,
    ) -> Result<(FundedAddressData, bool)> {
        let vecs = self.vecs;
        Ok(match vecs.primary(addr_type, type_index)?.decode() {
            DecodedAddrState::Funded(index) => (vecs.funded.collect_one(index).data()?, true),
            DecodedAddrState::ExtendedEmpty(index) => {
                (vecs.extended_empty.collect_one(index).data()?.into(), false)
            }
            DecodedAddrState::Empty(data) => (data.into(), false),
        })
    }
}

impl AddrStateRead<'_, Ro> {
    /// Non-blocking residency-guarded [`Self::addr_data`]: returns `None` if any lock is
    /// contended or a touched disk page is not resident in memory.
    pub fn try_addr_data_resident(
        &self,
        addr_type: OutputType,
        type_index: TypeIndex,
    ) -> Option<Result<(FundedAddressData, bool)>> {
        if let Some(changed) = self.changed(addr_type, type_index) {
            return Some(Ok(changed));
        }
        let vecs = self.vecs;
        let primary = match vecs.try_primary_resident(addr_type, type_index)? {
            Ok(primary) => primary,
            Err(err) => return Some(Err(err)),
        };
        match primary.decode() {
            DecodedAddrState::Funded(index) => Some(
                vecs.funded
                    .try_collect_one_resident(index)?
                    .data()
                    .map(|data| (data, true)),
            ),
            DecodedAddrState::ExtendedEmpty(index) => Some(
                vecs.extended_empty
                    .try_collect_one_resident(index)?
                    .data()
                    .map(|data| (data.into(), false)),
            ),
            DecodedAddrState::Empty(data) => Some(Ok((data.into(), false))),
        }
    }
}
