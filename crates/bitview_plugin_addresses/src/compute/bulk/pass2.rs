use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
};

use bitview_cohort::{AddressTypeId, AmountRange, AmountRangeId};
use bitview_plugin_indexer::genesis_output;
use bitview_primitives::{AddrTypeId, ExtendedEmptyAddressIndex, FundedAddressIndex};
use bitview_primitives::{Cents, Height, OutputType, Sats};
use parking_lot::Mutex;
use vecdb::{OverflowVecValue, set_page_cache};

use crate::{
    addr::{
        AddrReceiveStatus, AddressState, BulkPartitionState, Calendar, DecodedAddrState,
        EmptyAddressData, FundedAddressData, FundedAddressDataCompact, MemberState, YearSats,
    },
    block::{OutflowKind, ReceivedSummary, apply_outflow, apply_receive},
    compute::block_loop::Lost,
    state::{
        AddrCohortState, AddrMove, AddrPlace, Breakdown, Change, CohortSink, ExposedBalances,
        RealizedOps,
    },
};

use super::{
    deltas::{
        BANDS, BandBlockDelta, BandStock, ExposedBlockAcc, MemberBlockDelta, MemberCoreDelta,
        MemberStock, SLICE_BITS, SLICE_MASK, SharedSliceDeltas, TimeSliceSpools, YEARS,
    },
    spool::{self, LOCAL_MASK, PART_BITS, SpoolEvent},
};

const READ_CHUNK_BYTES: usize = 1024 * 1024;
const _: () = assert!(
    PART_BITS < 30,
    "partition-local slab index fits in AddressState payload"
);

/// Complete live + emptied address state for one `PART_LEN` partition.
///
/// `primary[local]` holds `AddressState::from_raw(0)` while an address is unseen,
/// `Funded(slab_idx)` into the dense `funded_slab` while live, or inline `Empty` /
/// `ExtendedEmpty(w)` into `empty_wide` once emptied. At EOF, `primary` is compacted in place into
/// the partition's final `primaries` vector in ascending local address order.
struct PartitionStore {
    primary: Vec<AddressState>,
    funded_slab: Vec<FundedAddressDataCompact>,
    funded_free: Vec<u32>,
    funded_overflow: Vec<FundedAddressData>,
    funded_overflow_free: Vec<u32>,
    empty_wide: Vec<EmptyAddressData>,
    empty_wide_free: Vec<u32>,
    funded_len: usize,
}

impl PartitionStore {
    fn new(part_len: usize) -> Self {
        Self {
            primary: vec![AddressState::from_raw(0); part_len],
            funded_slab: Vec::new(),
            funded_free: Vec::new(),
            funded_overflow: Vec::new(),
            funded_overflow_free: Vec::new(),
            empty_wide: Vec::new(),
            empty_wide_free: Vec::new(),
            funded_len: 0,
        }
    }

    fn alloc_overflow(&mut self, data: FundedAddressData) -> usize {
        if let Some(index) = self.funded_overflow_free.pop() {
            let index = index as usize;
            self.funded_overflow[index] = data;
            index
        } else {
            let index = self.funded_overflow.len();
            self.funded_overflow.push(data);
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
                self.funded_overflow[ov] = *data;
                old
            }
            (Some(ov), Some(compact)) => {
                self.funded_overflow_free.push(ov as u32);
                compact
            }
            (None, Some(compact)) => compact,
            (None, None) => {
                let ov = self.alloc_overflow(*data);
                FundedAddressDataCompact::from_overflow_index(ov)
            }
        }
    }

    fn decode_slot(
        funded_slab: &[FundedAddressDataCompact],
        funded_overflow: &[FundedAddressData],
        slot: usize,
    ) -> FundedAddressData {
        let compact = funded_slab[slot];
        match compact.overflow_index() {
            Some(ov) => funded_overflow[ov],
            None => FundedAddressData::from_compact(compact),
        }
    }

    fn load_for_receive(&mut self, local_idx: u32) -> (Option<usize>, FundedAddressData) {
        let prev = self.primary[local_idx as usize];
        if prev.raw() == 0 {
            return (None, FundedAddressData::default());
        }
        match prev.decode() {
            DecodedAddrState::Funded(slot) => {
                let slot = usize::from(slot);
                (
                    Some(slot),
                    Self::decode_slot(&self.funded_slab, &self.funded_overflow, slot),
                )
            }
            DecodedAddrState::Empty(empty) => (None, FundedAddressData::from(&empty)),
            DecodedAddrState::ExtendedEmpty(ext_idx) => {
                let w = usize::from(ext_idx);
                let empty = self.empty_wide[w].clone();
                self.empty_wide_free.push(w as u32);
                (None, FundedAddressData::from(&empty))
            }
        }
    }

    fn load_for_spend(&self, local_idx: u32) -> (usize, FundedAddressData) {
        match self.primary[local_idx as usize].decode() {
            DecodedAddrState::Funded(slot) => {
                let slot = usize::from(slot);
                (
                    slot,
                    Self::decode_slot(&self.funded_slab, &self.funded_overflow, slot),
                )
            }
            _ => unreachable!("spent address must be funded"),
        }
    }

    fn store_active(&mut self, local_idx: u32, slot: Option<usize>, data: &FundedAddressData) {
        let idx = local_idx as usize;
        if data.is_funded() {
            if let Some(slot) = slot {
                let old = self.funded_slab[slot];
                let compact = self.encode_replace(old, data);
                self.funded_slab[slot] = compact;
            } else {
                let compact = self.encode_fresh(data);
                let slot = if let Some(free) = self.funded_free.pop() {
                    let free = free as usize;
                    self.funded_slab[free] = compact;
                    free
                } else {
                    let slot = self.funded_slab.len();
                    self.funded_slab.push(compact);
                    slot
                };
                self.funded_len += 1;
                let encoded = AddressState::from_funded(FundedAddressIndex::from(slot));
                debug_assert_ne!(encoded.raw(), 0);
                self.primary[idx] = encoded;
            }
        } else {
            if let Some(slot) = slot {
                if let Some(ov) = self.funded_slab[slot].overflow_index() {
                    self.funded_overflow_free.push(ov as u32);
                }
                self.funded_free.push(slot as u32);
                self.funded_len -= 1;
            }
            let empty = EmptyAddressData::from(data);
            if let Some(inline) = AddressState::from_empty(&empty) {
                debug_assert_ne!(
                    inline.raw(),
                    0,
                    "non-empty tx_count encodes non-zero inline state"
                );
                self.primary[idx] = inline;
            } else {
                let w = if let Some(free) = self.empty_wide_free.pop() {
                    let free = free as usize;
                    self.empty_wide[free] = empty;
                    free
                } else {
                    let w = self.empty_wide.len();
                    self.empty_wide.push(empty);
                    w
                };
                self.primary[idx] =
                    AddressState::from_extended_empty(ExtendedEmptyAddressIndex::from(w));
            }
        }
    }

    fn into_final(mut self) -> BulkPartitionState {
        let mut funded_out = Vec::with_capacity(self.funded_len);
        let mut ext_empty_out = Vec::new();
        for state in &mut self.primary {
            debug_assert_ne!(
                state.raw(),
                0,
                "every address in 0..total was touched at least once"
            );
            match state.decode() {
                DecodedAddrState::Funded(slot) => {
                    let data = Self::decode_slot(
                        &self.funded_slab,
                        &self.funded_overflow,
                        usize::from(slot),
                    );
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
        debug_assert_eq!(funded_out.len(), self.funded_len);

        BulkPartitionState {
            primaries: self.primary,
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
    slice_never_spent: Vec<(u16, u8, i64)>,
    slice_bands: Vec<(u16, u8, BandBlockDelta)>,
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
            slice_never_spent: Vec::new(),
            slice_bands: Vec::new(),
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
                self.slice_never_spent.push((h_off, y as u8, ns));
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
                exposed_supply: u64::from(state.exposed_supply) as i64 - prev.exposed_supply as i64,
                sent: u64::from(state.inner.sent),
                cap_delta: state.inner.realized.cap_raw().inner() as i128 - prev.cap_raw as i128,
                profit_raw: state.inner.realized.profit_raw().inner(),
                loss_raw: state.inner.realized.loss_raw().inner(),
            };
            if !delta.is_zero() {
                self.slice_bands.push((h_off, b as u8, delta));
            }
            state.inner.reset_block();
        }
        self.exposed_acc
            .drain_encoded(h_off, &mut self.slice_exposed_bytes);
    }

    fn flush_slice(&mut self, slice: usize, ctx: &Pass2Context<'_>) -> io::Result<()> {
        if !self.slice_members.is_empty() || !self.slice_last_signed.is_empty() {
            let mut dst = ctx.slice_type_deltas[slice].lock();
            for (h_off, core) in &self.slice_members {
                dst[usize::from(*h_off)].core.add_assign(core);
            }
            for &(h_off, y, delta) in &self.slice_last_signed {
                dst[usize::from(h_off)].last_signed[usize::from(y)] += delta;
            }
            self.slice_members.clear();
            self.slice_last_signed.clear();
        }
        if !self.slice_never_spent.is_empty() || !self.slice_bands.is_empty() {
            let mut dst = ctx.slice_shared_deltas[slice].lock();
            for &(h_off, y, sats) in &self.slice_never_spent {
                dst.never_spent[usize::from(h_off)].0[usize::from(y)] += sats;
            }
            for (h_off, band, delta) in &self.slice_bands {
                dst.bands[usize::from(*h_off)].0[usize::from(*band)].add_assign(delta);
            }
            self.slice_never_spent.clear();
            self.slice_bands.clear();
        }
        if !self.slice_exposed_bytes.is_empty() {
            ctx.time_slices
                .append_exposed(slice, &self.slice_exposed_bytes)?;
            self.slice_exposed_bytes.clear();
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
    pub slice_shared_deltas: &'a [Mutex<SharedSliceDeltas>],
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
            let (mut sink, member) = self
                .analytics
                .as_mut()
                .map(PartitionAnalytics::sink)
                .unzip();
            apply_outflow(
                &mut data,
                lost.value,
                &mut sink,
                self.output_type,
                member,
                &calendar,
                OutflowKind::Lost {
                    creation_price: lost.creation_price,
                },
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
                a.flush_slice(self.cur_slice, self.ctx)?;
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
        let (mut sink, member) = self
            .analytics
            .as_mut()
            .map(PartitionAnalytics::sink)
            .unzip();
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
        let (mut sink, member) = self
            .analytics
            .as_mut()
            .map(PartitionAnalytics::sink)
            .unzip();
        apply_outflow(
            &mut a_addr.data,
            value,
            &mut sink,
            self.output_type,
            member,
            &calendar,
            OutflowKind::Send {
                prev_price,
                current_price,
                is_first_encounter,
                also_received,
            },
        );
    }
}

/// Replays one contiguous partition (`part_len` addresses) from its chronological spool file in a
/// direct-indexed `PartitionStore`, flushing per-slice deltas as time advances and returning the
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
