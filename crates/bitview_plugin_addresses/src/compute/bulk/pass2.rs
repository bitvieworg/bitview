use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
};

use bitview_cohort::{AddressTypeId, AmountRange, AmountRangeId};
use bitview_plugin_indexer::genesis_output;
use bitview_primitives::{AddrTypeId, ExtendedEmptyAddressIndex, FundedAddressIndex};
use brk_types::{Cents, Height, OutputType, Sats};
use parking_lot::Mutex;
use vecdb::{OverflowVecValue, set_page_cache};

use crate::{
    addr::{
        AddrReceiveStatus, AddressState, BulkPartitionState, Calendar, DecodedAddrState,
        EmptyAddressData, FundedAddressData, FundedAddressDataCompact, MemberState, YearSats,
    },
    block::{ReceivedSummary, apply_lost, apply_receive, apply_send},
    compute::block_loop::Lost,
    state::{
        AddrCohortState, AddrMove, AddrPlace, Breakdown, Change, CohortSink, ExposedBalances,
        RealizedOps,
    },
};

use super::{
    deltas::{
        BANDS, BandBlockDelta, BandStock, ExposedBlockAcc, MemberBlockDelta, MemberCoreDelta,
        MemberStock, SLICE_BITS, SLICE_MASK, TimeSliceSpools, YEARS, encode_band_delta,
        encode_never_spent_delta,
    },
    spool::{self, LOCAL_MASK, PART_BITS, SpoolEvent},
};

const EMPTY_KEY: u32 = u32::MAX;
const READ_CHUNK_BYTES: usize = 1024 * 1024;

fn zero_compact() -> FundedAddressDataCompact {
    FundedAddressDataCompact::new(0, 0, 0, 0, 0, 0, 0).expect("zero compact record fits")
}

/// Partition-local SoA open-addressed hash table holding currently funded addresses for one
/// contiguous `PART_LEN` partition. Stores complete lifetime `FundedAddressData` (with an
/// overflow sidecar for whale addresses), so no empty-cycle bias or reduction pass is needed.
struct FundedTable {
    keys: Vec<u32>,
    vals: Vec<FundedAddressDataCompact>,
    overflow: Vec<FundedAddressData>,
    overflow_free: Vec<usize>,
    len: usize,
}

impl FundedTable {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            vals: Vec::new(),
            overflow: Vec::new(),
            overflow_free: Vec::new(),
            len: 0,
        }
    }

    fn slot_of(local_idx: u32, cap: usize) -> usize {
        let h = local_idx.wrapping_mul(0x9E37_79B9);
        ((u64::from(h) * cap as u64) >> 32) as usize
    }

    fn find_slot(&self, local_idx: u32) -> Option<usize> {
        let cap = self.keys.len();
        if cap == 0 {
            return None;
        }
        let mut slot = Self::slot_of(local_idx, cap);
        loop {
            let key = self.keys[slot];
            if key == EMPTY_KEY {
                return None;
            }
            if key == local_idx {
                return Some(slot);
            }
            slot += 1;
            if slot == cap {
                slot = 0;
            }
        }
    }

    fn ensure_capacity(&mut self) {
        let cap = self.keys.len();
        if cap != 0 && (self.len + 1) * 4 < cap * 3 {
            return;
        }
        let new_cap = if cap == 0 { 64 } else { cap + (cap >> 1) };
        let mut new_keys = vec![EMPTY_KEY; new_cap];
        let mut new_vals = vec![zero_compact(); new_cap];
        for (&key, &val) in self.keys.iter().zip(&self.vals) {
            if key == EMPTY_KEY {
                continue;
            }
            let mut slot = Self::slot_of(key, new_cap);
            while new_keys[slot] != EMPTY_KEY {
                slot += 1;
                if slot == new_cap {
                    slot = 0;
                }
            }
            new_keys[slot] = key;
            new_vals[slot] = val;
        }
        self.keys = new_keys;
        self.vals = new_vals;
    }

    fn alloc_overflow(&mut self, data: FundedAddressData) -> usize {
        if let Some(index) = self.overflow_free.pop() {
            self.overflow[index] = data;
            index
        } else {
            let index = self.overflow.len();
            self.overflow.push(data);
            index
        }
    }

    fn encode_fresh(&mut self, data: &FundedAddressData) -> FundedAddressDataCompact {
        if let Some(compact) = data.to_compact() {
            compact
        } else {
            let index = self.alloc_overflow(*data);
            FundedAddressDataCompact::from_overflow_index(index)
        }
    }

    fn encode_replace(
        &mut self,
        old: FundedAddressDataCompact,
        data: &FundedAddressData,
    ) -> FundedAddressDataCompact {
        match (old.overflow_index(), data.to_compact()) {
            (Some(ov), None) => {
                self.overflow[ov] = *data;
                old
            }
            (Some(ov), Some(compact)) => {
                self.overflow_free.push(ov);
                compact
            }
            (None, Some(compact)) => compact,
            (None, None) => {
                let ov = self.alloc_overflow(*data);
                FundedAddressDataCompact::from_overflow_index(ov)
            }
        }
    }

    fn decode_slot(&self, slot: usize) -> FundedAddressData {
        let compact = self.vals[slot];
        match compact.overflow_index() {
            Some(ov) => self.overflow[ov],
            None => FundedAddressData::from_compact(compact),
        }
    }

    fn insert(&mut self, local_idx: u32, data: &FundedAddressData) {
        self.ensure_capacity();
        let cap = self.keys.len();
        let mut slot = Self::slot_of(local_idx, cap);
        while self.keys[slot] != EMPTY_KEY {
            debug_assert_ne!(self.keys[slot], local_idx);
            slot += 1;
            if slot == cap {
                slot = 0;
            }
        }
        let compact = self.encode_fresh(data);
        self.keys[slot] = local_idx;
        self.vals[slot] = compact;
        self.len += 1;
    }

    fn update_slot(&mut self, slot: usize, data: &FundedAddressData) {
        let old = self.vals[slot];
        self.vals[slot] = self.encode_replace(old, data);
    }

    fn remove_slot(&mut self, slot: usize) {
        if let Some(ov) = self.vals[slot].overflow_index() {
            self.overflow_free.push(ov);
        }
        let cap = self.keys.len();
        let mut hole = slot;
        let mut cur = hole + 1;
        if cur == cap {
            cur = 0;
        }
        loop {
            let key = self.keys[cur];
            if key == EMPTY_KEY {
                self.keys[hole] = EMPTY_KEY;
                break;
            }
            let ideal = Self::slot_of(key, cap);
            let dist_cur = if cur >= ideal {
                cur - ideal
            } else {
                cap - ideal + cur
            };
            let dist_hole = if hole >= ideal {
                hole - ideal
            } else {
                cap - ideal + hole
            };
            if dist_hole < dist_cur {
                self.keys[hole] = key;
                self.vals[hole] = self.vals[cur];
                hole = cur;
            }
            cur += 1;
            if cur == cap {
                cur = 0;
            }
        }
        self.len -= 1;
    }
}

/// Complete live + emptied address state for one `PART_LEN` partition.
///
/// `empty_primary[local]` holds `AddressState::from_raw(0)` while an address is unseen or live in
/// `funded`; once emptied, it holds either the final inline `AddressState` or a pointer into
/// `empty_wide`. At EOF, `empty_primary` becomes the partition's final `primaries` vector in place.
struct PartitionStore {
    funded: FundedTable,
    empty_primary: Vec<AddressState>,
    empty_wide: Vec<EmptyAddressData>,
    empty_wide_free: Vec<usize>,
}

impl PartitionStore {
    fn new(part_len: usize) -> Self {
        Self {
            funded: FundedTable::new(),
            empty_primary: vec![AddressState::from_raw(0); part_len],
            empty_wide: Vec::new(),
            empty_wide_free: Vec::new(),
        }
    }

    fn load_for_receive(&mut self, local_idx: u32) -> (Option<usize>, FundedAddressData) {
        if let Some(slot) = self.funded.find_slot(local_idx) {
            return (Some(slot), self.funded.decode_slot(slot));
        }
        let idx = local_idx as usize;
        let prev = self.empty_primary[idx];
        if prev.raw() == 0 {
            return (None, FundedAddressData::default());
        }
        self.empty_primary[idx] = AddressState::from_raw(0);
        let data = match prev.decode() {
            DecodedAddrState::Empty(empty) => FundedAddressData::from(&empty),
            DecodedAddrState::ExtendedEmpty(ext_idx) => {
                let w = usize::from(ext_idx);
                let empty = self.empty_wide[w].clone();
                self.empty_wide_free.push(w);
                FundedAddressData::from(&empty)
            }
            DecodedAddrState::Funded(_) => unreachable!("funded tag only set during finalization"),
        };
        (None, data)
    }

    fn load_for_spend(&self, local_idx: u32) -> (usize, FundedAddressData) {
        let slot = self
            .funded
            .find_slot(local_idx)
            .expect("spent address must be funded");
        (slot, self.funded.decode_slot(slot))
    }

    fn store_active(&mut self, local_idx: u32, slot: Option<usize>, data: &FundedAddressData) {
        if data.is_funded() {
            if let Some(slot) = slot {
                self.funded.update_slot(slot, data);
            } else {
                self.funded.insert(local_idx, data);
            }
        } else {
            if let Some(slot) = slot {
                self.funded.remove_slot(slot);
            }
            let empty = EmptyAddressData::from(data);
            let idx = local_idx as usize;
            if let Some(inline) = AddressState::from_empty(&empty) {
                debug_assert_ne!(
                    inline.raw(),
                    0,
                    "non-empty tx_count encodes non-zero inline state"
                );
                self.empty_primary[idx] = inline;
            } else {
                let w = if let Some(free) = self.empty_wide_free.pop() {
                    self.empty_wide[free] = empty;
                    free
                } else {
                    let w = self.empty_wide.len();
                    self.empty_wide.push(empty);
                    w
                };
                self.empty_primary[idx] =
                    AddressState::from_extended_empty(ExtendedEmptyAddressIndex::from(w));
            }
        }
    }

    fn into_final(mut self) -> BulkPartitionState {
        for (slot, &key) in self.funded.keys.iter().enumerate() {
            if key != EMPTY_KEY {
                let idx = key as usize;
                debug_assert_eq!(self.empty_primary[idx].raw(), 0);
                self.empty_primary[idx] =
                    AddressState::from_funded(FundedAddressIndex::from(slot));
            }
        }

        let mut funded_out = Vec::with_capacity(self.funded.len);
        let mut ext_empty_out = Vec::new();
        for state in &mut self.empty_primary {
            debug_assert_ne!(
                state.raw(),
                0,
                "every address in 0..total was touched at least once"
            );
            match state.decode() {
                DecodedAddrState::Funded(slot) => {
                    let data = self.funded.decode_slot(usize::from(slot));
                    let local_funded = funded_out.len();
                    funded_out.push(data);
                    *state = AddressState::from_funded(FundedAddressIndex::from(local_funded));
                }
                DecodedAddrState::ExtendedEmpty(w) => {
                    let data = self.empty_wide[usize::from(w)].clone();
                    let local_ext = ext_empty_out.len();
                    ext_empty_out.push(data);
                    *state = AddressState::from_extended_empty(ExtendedEmptyAddressIndex::from(
                        local_ext,
                    ));
                }
                DecodedAddrState::Empty(_) => {}
            }
        }

        BulkPartitionState {
            primaries: self.empty_primary,
            funded: funded_out,
            extended_empty: ext_empty_out,
        }
    }
}

struct ActiveAddr {
    local_idx: u32,
    slot: Option<usize>,
    data: FundedAddressData,
    has_recv: bool,
    has_spent_in_block: bool,
}

struct PartitionSink<'a> {
    amount_range: &'a mut AmountRange<AddrCohortState>,
    prev_bands: &'a mut [BandStock; BANDS],
    dirty_bands: &'a mut u16,
    exposed: &'a mut ExposedBlockAcc,
}

impl PartitionSink<'_> {
    fn touch_band(&mut self, bucket: AmountRangeId) -> &mut AddrCohortState {
        let idx = bucket.index();
        let bit = 1u16 << idx;
        let state = bucket.select_mut(self.amount_range);
        if *self.dirty_bands & bit == 0 {
            *self.dirty_bands |= bit;
            self.prev_bands[idx] = BandStock::capture(state);
        }
        state
    }
}

impl CohortSink for PartitionSink<'_> {
    fn moved(&mut self, from: Option<AddrPlace>, to: Option<AddrPlace>) {
        ExposedBalances::bin_deltas(AddrMove { from, to }, |bin, d_count, d_sum| {
            self.exposed.add(bin, d_count, d_sum);
        });
    }

    fn change(&mut self, bucket: AmountRangeId, change: Change) {
        self.touch_band(bucket).apply(change);
    }
}

/// Metrics and slice-buffered delta state held by one Pass 2 worker when `address_type.is_some()`.
struct PartitionAnalytics {
    address_type: AddressTypeId,
    member: MemberState,
    prev_stock: MemberStock,
    prev_last_signed: YearSats<u64>,
    amount_range: AmountRange<AddrCohortState>,
    prev_bands: [BandStock; BANDS],
    dirty_bands: u16,
    exposed_acc: ExposedBlockAcc,
    // Bounded to a single `SLICE_LEN`-block slice and flushed on every slice boundary.
    slice_members: Vec<(u16, MemberCoreDelta)>,
    slice_last_signed: Vec<(u16, u8, i64)>,
    slice_never_spent_bytes: Vec<u8>,
    slice_band_bytes: Vec<u8>,
    slice_exposed_bytes: Vec<u8>,
}

impl PartitionAnalytics {
    fn new(address_type: AddressTypeId) -> Self {
        Self {
            address_type,
            member: MemberState::default(),
            prev_stock: MemberStock::default(),
            prev_last_signed: YearSats::default(),
            amount_range: AmountRange::default(),
            prev_bands: [BandStock::default(); BANDS],
            dirty_bands: 0,
            exposed_acc: ExposedBlockAcc::new(),
            slice_members: Vec::new(),
            slice_last_signed: Vec::new(),
            slice_never_spent_bytes: Vec::new(),
            slice_band_bytes: Vec::new(),
            slice_exposed_bytes: Vec::new(),
        }
    }

    fn sink(&mut self) -> (PartitionSink<'_>, &mut MemberState) {
        let sink = PartitionSink {
            amount_range: &mut self.amount_range,
            prev_bands: &mut self.prev_bands,
            dirty_bands: &mut self.dirty_bands,
            exposed: &mut self.exposed_acc,
        };
        (sink, &mut self.member)
    }

    fn begin_block(&mut self) {
        self.prev_stock = MemberStock::capture(&self.member);
        self.prev_last_signed = self.member.last_signed;
        self.member.reset_per_block();
        self.dirty_bands = 0;
    }

    fn finish_block(&mut self, height: usize) {
        let h_off = (height & SLICE_MASK) as u16;
        let core = MemberCoreDelta::from_block_step(&self.prev_stock, &self.member);
        if core != MemberCoreDelta::ZERO {
            self.slice_members.push((h_off, core));
        }
        for y in 0..YEARS {
            let cur = self.member.last_signed.0[y];
            let prev = self.prev_last_signed.0[y];
            if cur != prev {
                self.slice_last_signed
                    .push((h_off, y as u8, cur as i64 - prev as i64));
            }
            let ns = self.member.flows.never_spent.0[y];
            if ns != 0 {
                encode_never_spent_delta(h_off, y as u8, ns, &mut self.slice_never_spent_bytes);
            }
        }
        let mut dirty = self.dirty_bands;
        while dirty != 0 {
            let b = dirty.trailing_zeros() as usize;
            dirty &= dirty - 1;
            let state = AmountRangeId::ALL[b].select_mut(&mut self.amount_range);
            let prev = self.prev_bands[b];
            let diff_i32 = |a: u64, b: u64| {
                let d = a as i64 - b as i64;
                debug_assert!(i32::try_from(d).is_ok());
                d as i32
            };
            let delta = BandBlockDelta {
                addr_count: diff_i32(state.addr_count, prev.addr_count),
                utxo_count: diff_i32(state.inner.supply.utxo_count, prev.utxo_count),
                exposed_count: diff_i32(state.exposed_count, prev.exposed_count),
                value: u64::from(state.inner.supply.value) as i64 - prev.value as i64,
                exposed_supply: u64::from(state.exposed_supply) as i64
                    - prev.exposed_supply as i64,
                sent: u64::from(state.inner.sent),
                cap_delta: state.inner.realized.cap_raw().inner() as i128 - prev.cap_raw as i128,
                profit_raw: state.inner.realized.profit_raw().inner(),
                loss_raw: state.inner.realized.loss_raw().inner(),
            };
            if !delta.is_zero() {
                encode_band_delta(h_off, b as u8, &delta, &mut self.slice_band_bytes);
            }
            state.inner.reset_block();
        }
        self.exposed_acc
            .drain_encoded(h_off, &mut self.slice_exposed_bytes);
    }

    fn flush_slice(
        &mut self,
        slice: usize,
        slice_type_deltas: &[Mutex<Vec<MemberBlockDelta>>],
        time_slices: &TimeSliceSpools,
    ) -> io::Result<()> {
        if !self.slice_members.is_empty() || !self.slice_last_signed.is_empty() {
            let mut dst = slice_type_deltas[slice].lock();
            for &(h_off, ref core) in &self.slice_members {
                dst[usize::from(h_off)].core.add_assign(core);
            }
            for &(h_off, y, delta) in &self.slice_last_signed {
                dst[usize::from(h_off)].last_signed[usize::from(y)] += delta;
            }
            self.slice_members.clear();
            self.slice_last_signed.clear();
        }
        if !self.slice_band_bytes.is_empty() {
            time_slices.append_bands_chunk(slice, &self.slice_band_bytes)?;
            self.slice_band_bytes.clear();
        }
        if !self.slice_exposed_bytes.is_empty() {
            time_slices.append_exposed_chunk(slice, &self.slice_exposed_bytes)?;
            self.slice_exposed_bytes.clear();
        }
        if !self.slice_never_spent_bytes.is_empty() {
            time_slices.append_never_spent_chunk(slice, &self.slice_never_spent_bytes)?;
            self.slice_never_spent_bytes.clear();
        }
        Ok(())
    }
}

/// Shared read-only context passed to every Pass 2 partition worker.
pub(super) struct Pass2Context<'a> {
    pub prices: &'a [Cents],
    pub years: &'a [usize],
    pub year_starts: &'a [Height],
    pub slice_type_deltas: &'a [Mutex<Vec<MemberBlockDelta>>],
    pub time_slices: &'a TimeSliceSpools,
    pub lost: &'a [Lost],
}

struct PartitionReplay<'a> {
    output_type: OutputType,
    store: PartitionStore,
    analytics: Option<PartitionAnalytics>,
    active: Option<ActiveAddr>,
    ctx: &'a Pass2Context<'a>,
    part_lost: Vec<Lost>,
    lost_cursor: usize,
    cur_height: Option<usize>,
    cur_slice: usize,
}

impl<'a> PartitionReplay<'a> {
    fn new(
        storage_id: AddrTypeId,
        local_part: usize,
        part_len: usize,
        ctx: &'a Pass2Context<'a>,
    ) -> Self {
        let output_type = storage_id.output_type();
        let address_type = AddressTypeId::from_output_type(output_type);
        let part_start = local_part << PART_BITS;
        let part_end = part_start + part_len;
        let part_lost = if output_type == OutputType::P2PK65 {
            ctx.lost
                .iter()
                .copied()
                .filter(|l| {
                    let idx = usize::from(l.type_index);
                    idx >= part_start && idx < part_end
                })
                .collect()
        } else {
            Vec::new()
        };
        Self {
            output_type,
            store: PartitionStore::new(part_len),
            analytics: address_type.map(PartitionAnalytics::new),
            active: None,
            ctx,
            part_lost,
            lost_cursor: 0,
            cur_height: None,
            cur_slice: 0,
        }
    }

    fn calendar(&self, height: usize) -> Calendar<'a> {
        Calendar {
            height: Height::from(height),
            year: self.ctx.years[height],
            starts: self.ctx.year_starts,
        }
    }

    fn finish_active(&mut self) {
        if let Some(a) = self.active.take() {
            self.store.store_active(a.local_idx, a.slot, &a.data);
        }
    }

    fn apply_block_lost(&mut self, height: usize) {
        if self.lost_cursor >= self.part_lost.len()
            || self.part_lost[self.lost_cursor].height != height
        {
            return;
        }
        let calendar = self.calendar(height);
        while self.lost_cursor < self.part_lost.len()
            && self.part_lost[self.lost_cursor].height == height
        {
            let lost = self.part_lost[self.lost_cursor];
            let local_idx = u32::from(lost.type_index) & LOCAL_MASK;
            let (slot, mut data) = self.store.load_for_spend(local_idx);
            let (mut sink, member) = self.analytics.as_mut().map(PartitionAnalytics::sink).unzip();
            apply_lost(
                &mut data,
                lost.value,
                lost.creation_price,
                &mut sink,
                self.output_type,
                member,
                &calendar,
            );
            self.store.store_active(local_idx, Some(slot), &data);
            self.lost_cursor += 1;
        }
    }

    fn finish_current_block(&mut self, next_slice: Option<usize>) -> io::Result<()> {
        let Some(h) = self.cur_height else {
            return Ok(());
        };
        self.finish_active();
        self.apply_block_lost(h);
        if let Some(a) = self.analytics.as_mut() {
            a.finish_block(h);
            if next_slice != Some(self.cur_slice) {
                a.flush_slice(
                    self.cur_slice,
                    self.ctx.slice_type_deltas,
                    self.ctx.time_slices,
                )?;
            }
        }
        Ok(())
    }

    fn on_block(&mut self, next_height: usize) -> io::Result<()> {
        let next_slice = next_height >> SLICE_BITS;
        self.finish_current_block(Some(next_slice))?;
        self.cur_height = Some(next_height);
        self.cur_slice = next_slice;
        if let Some(a) = self.analytics.as_mut() {
            a.begin_block();
        }
        Ok(())
    }

    fn on_receive(&mut self, local_idx: u32, tx_count: u32, summary: &ReceivedSummary) {
        self.finish_active();
        let height = self.cur_height.expect("block header precedes events");
        let (slot, mut data) = self.store.load_for_receive(local_idx);
        data.tx_count += tx_count;
        let block_height = Height::from(height);
        if genesis_output(block_height).is_some() {
            self.active = Some(ActiveAddr {
                local_idx,
                slot,
                data,
                has_recv: false,
                has_spent_in_block: false,
            });
            return;
        }
        let status = AddrReceiveStatus::of(&data);
        let calendar = self.calendar(height);
        let price = self.ctx.prices[height];
        let (mut sink, member) = self.analytics.as_mut().map(PartitionAnalytics::sink).unzip();
        apply_receive(
            &mut data,
            status,
            summary,
            &mut sink,
            price,
            self.output_type,
            member,
            &calendar,
        );
        self.active = Some(ActiveAddr {
            local_idx,
            slot,
            data,
            has_recv: true,
            has_spent_in_block: false,
        });
    }

    fn on_spend(&mut self, local_idx: u32, tx_count: u32, value: Sats, creation_height: usize) {
        let height = self.cur_height.expect("block header precedes events");
        let same = self
            .active
            .as_ref()
            .is_some_and(|a| a.local_idx == local_idx);
        if !same {
            self.finish_active();
            let (slot, mut data) = self.store.load_for_spend(local_idx);
            data.tx_count += tx_count;
            self.active = Some(ActiveAddr {
                local_idx,
                slot: Some(slot),
                data,
                has_recv: false,
                has_spent_in_block: false,
            });
        }
        let a_addr = self.active.as_mut().unwrap();
        let is_first_encounter = !a_addr.has_spent_in_block;
        let also_received = a_addr.has_recv;
        a_addr.has_spent_in_block = true;

        let calendar = Calendar {
            height: Height::from(height),
            year: self.ctx.years[height],
            starts: self.ctx.year_starts,
        };
        let prev_price = self.ctx.prices[creation_height];
        let current_price = self.ctx.prices[height];
        let (mut sink, member) = self.analytics.as_mut().map(PartitionAnalytics::sink).unzip();
        apply_send(
            &mut a_addr.data,
            value,
            prev_price,
            is_first_encounter,
            also_received,
            &mut sink,
            current_price,
            self.output_type,
            member,
            &calendar,
        );
    }
}

/// Replays one contiguous partition (`part_len` addresses) from its chronological spool file in a
/// partition-local `FundedTable`, flushing per-slice deltas as time advances and returning the
/// partition's final `BulkPartitionState` (and `Breakdown`, when the type has analytics).
pub(super) fn replay_partition(
    storage_id: AddrTypeId,
    local_part: usize,
    part_len: usize,
    mut file: File,
    ctx: &Pass2Context<'_>,
) -> io::Result<(BulkPartitionState, Option<Breakdown>)> {
    let mut replay = PartitionReplay::new(storage_id, local_part, part_len, ctx);

    let len = file.stream_position()?;
    if len == 0 {
        debug_assert!(replay.part_lost.is_empty());
        return Ok((replay.store.into_final(), None));
    }
    set_page_cache(&file, true);
    file.seek(SeekFrom::Start(0))?;

    let mut read_buf = vec![0u8; READ_CHUNK_BYTES];
    let mut carry = 0usize;

    loop {
        let n = file.read(&mut read_buf[carry..])?;
        if n == 0 {
            debug_assert_eq!(
                carry, 0,
                "bulk partition spool {:?} part {local_part} truncated ({carry} trailing bytes)",
                replay.output_type
            );
            break;
        }
        let filled = carry + n;
        let bytes = &read_buf[..filled];
        let mut pos = 0usize;

        while let Some((event, consumed)) = spool::decode(&bytes[pos..]) {
            match event {
                SpoolEvent::Block(next_height) => replay.on_block(next_height)?,
                SpoolEvent::Receive {
                    local_idx,
                    tx_count,
                    summary,
                } => replay.on_receive(local_idx, tx_count, &summary),
                SpoolEvent::Spend {
                    local_idx,
                    tx_count,
                    value,
                    creation_height,
                } => replay.on_spend(local_idx, tx_count, value, creation_height),
            }
            pos += consumed;
        }

        carry = filled - pos;
        if carry > 0 {
            read_buf.copy_within(pos..filled, 0);
        }
    }

    // Flush the final block and slice, and drop the unlinked tempfile before returning.
    drop(file);
    replay.finish_current_block(None)?;
    debug_assert_eq!(
        replay.lost_cursor,
        replay.part_lost.len(),
        "every BIP30 lost output in partition must be applied"
    );

    let tip = replay.calendar(ctx.years.len() - 1);
    let output_type = replay.output_type;
    let state = replay.store.into_final();
    let breakdown = replay.analytics.and_then(|a| {
        if state.funded.is_empty() {
            debug_assert_eq!(
                (0, 0),
                (a.member.funded, u64::from(a.member.supply)),
                "partition {output_type:?}:{local_part} empty breakdown matches member totals"
            );
            return None;
        }
        let mut bd = Breakdown::default();
        for data in &state.funded {
            bd.add(a.address_type, AddrPlace::of(data, output_type), &tip);
        }
        debug_assert_eq!(
            bd.totals(),
            (a.member.funded, u64::from(a.member.supply)),
            "partition {output_type:?}:{local_part} breakdown matches member totals"
        );
        Some(bd)
    });

    Ok((state, breakdown))
}
