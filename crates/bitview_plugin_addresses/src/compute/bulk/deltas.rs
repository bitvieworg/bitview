use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    mem,
    path::Path,
};

use bitview_cohort::{AmountRange, AmountRangeId, VintageId};
use brk_error::Result;
use brk_types::{CentsSats, Sats};
use parking_lot::Mutex;
use rayon::prelude::*;
use tempfile::tempfile_in;
use vecdb::set_page_cache;

use crate::{
    addr::{BlockActivityCounts, ExposureFlows, MemberState, ReuseState, YearSats},
    state::{AddrCohortState, EXPOSED_BINS, ExposedBalances, RealizedOps},
};

/// Blocks per time slice (`4,096` -> ~240 slices on mainnet, bounding Pass 2 worker slice buffers
/// and Pass 3 double-buffered `ExposedSliceAcc` accumulators).
pub(super) const SLICE_BITS: u32 = 12;
pub(super) const SLICE_LEN: usize = 1 << SLICE_BITS;
pub(super) const SLICE_MASK: usize = SLICE_LEN - 1;

const SPOOL_ALIGN_BYTES: usize = 16 * 1024;
const SLICE_FLUSH_THRESHOLD: usize = 64 * 1024;
pub(super) const EXPOSED_READ_BUF_BYTES: usize = 2 * 1024 * 1024;

pub(super) const YEARS: usize = VintageId::ALL.len();
pub(super) const BANDS: usize = AmountRangeId::ALL.len();
const _: () = assert!(YEARS <= u8::MAX as usize, "year index fits in u8");
const _: () = assert!(BANDS <= 16, "dirty_bands is u16");

const EXPOSED_DIRTY_WORDS: usize = EXPOSED_BINS.div_ceil(64);

fn add_signed(value: u64, delta: i64) -> u64 {
    debug_assert!(value.checked_add_signed(delta).is_some());
    value.wrapping_add_signed(delta)
}

macro_rules! define_member_core_delta {
    ($($field:ident : $ty:ty),+ $(,)?) => {
        /// Scalar stock deltas and per-block flow totals for one block of a [`MemberState`]
        /// (excluding the per-year `last_signed` and `never_spent` arrays).
        #[derive(Clone, Copy, Default, PartialEq, Eq)]
        pub(super) struct MemberCoreDelta {
            $(pub $field: $ty),+
        }

        impl MemberCoreDelta {
            pub(super) const ZERO: Self = Self {
                $($field: 0),+
            };

            pub(super) fn add_assign(&mut self, rhs: &Self) {
                $(self.$field += rhs.$field;)+
            }
        }
    };
}

define_member_core_delta! {
    funded: i32,
    empty: i32,
    supply: i64,
    reused_funded: i32,
    reused_total: i32,
    reused_supply: i64,
    respent_funded: i32,
    respent_total: i32,
    respent_supply: i64,
    exposed_funded: i32,
    exposed_total: i32,
    exposed_supply: i64,
    outputs: u32,
    inputs: u32,
    reactivated: u32,
    sending: u32,
    receiving: u32,
    bidirectional: u32,
    reused_output_events: u32,
    reused_input_events: u32,
    reused_active: u32,
    respent_output_events: u32,
    respent_input_events: u32,
    respent_active: u32,
    exposed_output_events: u32,
    exposed_input_events: u32,
    exposed_active: u32,
    inflow: u64,
}

impl MemberCoreDelta {
    pub(super) fn from_block_step(prev: &MemberStock, cur: &MemberState) -> Self {
        let MemberState {
            funded,
            empty,
            supply,
            outputs,
            inputs,
            activity: BlockActivityCounts {
                reactivated,
                sending,
                receiving,
                bidirectional,
            },
            reused: ReuseState {
                funded: reused_funded,
                total: reused_total,
                supply: reused_supply,
                output_events: reused_output_events,
                input_events: reused_input_events,
                active: reused_active,
            },
            respent: ReuseState {
                funded: respent_funded,
                total: respent_total,
                supply: respent_supply,
                output_events: respent_output_events,
                input_events: respent_input_events,
                active: respent_active,
            },
            exposed: ReuseState {
                funded: exposed_funded,
                total: exposed_total,
                supply: exposed_supply,
                output_events: exposed_output_events,
                input_events: exposed_input_events,
                active: exposed_active,
            },
            flows: ExposureFlows {
                inflow,
                never_spent: _,
            },
            last_signed: _,
        } = *cur;

        let diff_i32 = |a: u64, b: u64| {
            let d = a as i64 - b as i64;
            debug_assert!(i32::try_from(d).is_ok());
            d as i32
        };
        let as_u32 = |v: u64| {
            debug_assert!(u32::try_from(v).is_ok());
            v as u32
        };
        Self {
            funded: diff_i32(funded, prev.funded),
            empty: diff_i32(empty, prev.empty),
            supply: u64::from(supply) as i64 - prev.supply as i64,
            reused_funded: diff_i32(reused_funded, prev.reused_funded),
            reused_total: diff_i32(reused_total, prev.reused_total),
            reused_supply: u64::from(reused_supply) as i64 - prev.reused_supply as i64,
            respent_funded: diff_i32(respent_funded, prev.respent_funded),
            respent_total: diff_i32(respent_total, prev.respent_total),
            respent_supply: u64::from(respent_supply) as i64 - prev.respent_supply as i64,
            exposed_funded: diff_i32(exposed_funded, prev.exposed_funded),
            exposed_total: diff_i32(exposed_total, prev.exposed_total),
            exposed_supply: u64::from(exposed_supply) as i64 - prev.exposed_supply as i64,
            outputs: as_u32(outputs),
            inputs: as_u32(inputs),
            reactivated,
            sending,
            receiving,
            bidirectional,
            reused_output_events: as_u32(reused_output_events),
            reused_input_events: as_u32(reused_input_events),
            reused_active: as_u32(reused_active),
            respent_output_events: as_u32(respent_output_events),
            respent_input_events: as_u32(respent_input_events),
            respent_active: as_u32(respent_active),
            exposed_output_events: as_u32(exposed_output_events),
            exposed_input_events: as_u32(exposed_input_events),
            exposed_active: as_u32(exposed_active),
            inflow: u64::from(inflow),
        }
    }
}

/// Snapshot of a [`MemberState`]'s scalar stock fields before one block in a partition.
#[derive(Clone, Copy, Default)]
pub(super) struct MemberStock {
    pub funded: u64,
    pub empty: u64,
    pub supply: u64,
    pub reused_funded: u64,
    pub reused_total: u64,
    pub reused_supply: u64,
    pub respent_funded: u64,
    pub respent_total: u64,
    pub respent_supply: u64,
    pub exposed_funded: u64,
    pub exposed_total: u64,
    pub exposed_supply: u64,
}

impl MemberStock {
    pub(super) fn capture(state: &MemberState) -> Self {
        let MemberState {
            funded,
            empty,
            supply,
            outputs: _,
            inputs: _,
            activity: BlockActivityCounts {
                reactivated: _,
                sending: _,
                receiving: _,
                bidirectional: _,
            },
            reused: ReuseState {
                funded: reused_funded,
                total: reused_total,
                supply: reused_supply,
                output_events: _,
                input_events: _,
                active: _,
            },
            respent: ReuseState {
                funded: respent_funded,
                total: respent_total,
                supply: respent_supply,
                output_events: _,
                input_events: _,
                active: _,
            },
            exposed: ReuseState {
                funded: exposed_funded,
                total: exposed_total,
                supply: exposed_supply,
                output_events: _,
                input_events: _,
                active: _,
            },
            flows: ExposureFlows {
                inflow: _,
                never_spent: _,
            },
            last_signed: _,
        } = *state;
        Self {
            funded,
            empty,
            supply: u64::from(supply),
            reused_funded,
            reused_total,
            reused_supply: u64::from(reused_supply),
            respent_funded,
            respent_total,
            respent_supply: u64::from(respent_supply),
            exposed_funded,
            exposed_total,
            exposed_supply: u64::from(exposed_supply),
        }
    }
}

/// Complete per-block delta for one [`MemberState`] (core fields + `last_signed` by year).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct MemberBlockDelta {
    pub core: MemberCoreDelta,
    pub last_signed: [i64; YEARS],
}

impl Default for MemberBlockDelta {
    fn default() -> Self {
        Self::ZERO
    }
}

impl MemberBlockDelta {
    pub(super) const ZERO: Self = Self {
        core: MemberCoreDelta::ZERO,
        last_signed: [0; YEARS],
    };

    pub(super) fn is_zero(&self) -> bool {
        self.core == MemberCoreDelta::ZERO && self.last_signed == [0; YEARS]
    }

    pub(super) fn add_assign(&mut self, rhs: &Self) {
        self.core.add_assign(&rhs.core);
        for (dst, &src) in self.last_signed.iter_mut().zip(&rhs.last_signed) {
            *dst += src;
        }
    }

    pub(super) fn apply_to(&self, state: &mut MemberState, never_spent: YearSats<i64>) {
        let c = &self.core;
        let MemberState {
            funded,
            empty,
            supply,
            outputs,
            inputs,
            activity,
            reused,
            respent,
            exposed,
            flows,
            last_signed,
        } = state;
        *funded = add_signed(*funded, i64::from(c.funded));
        *empty = add_signed(*empty, i64::from(c.empty));
        *supply = Sats::from(add_signed(u64::from(*supply), c.supply));
        *outputs = u64::from(c.outputs);
        *inputs = u64::from(c.inputs);
        *activity = BlockActivityCounts {
            reactivated: c.reactivated,
            sending: c.sending,
            receiving: c.receiving,
            bidirectional: c.bidirectional,
        };
        *reused = ReuseState {
            funded: add_signed(reused.funded, i64::from(c.reused_funded)),
            total: add_signed(reused.total, i64::from(c.reused_total)),
            supply: Sats::from(add_signed(u64::from(reused.supply), c.reused_supply)),
            output_events: u64::from(c.reused_output_events),
            input_events: u64::from(c.reused_input_events),
            active: u64::from(c.reused_active),
        };
        *respent = ReuseState {
            funded: add_signed(respent.funded, i64::from(c.respent_funded)),
            total: add_signed(respent.total, i64::from(c.respent_total)),
            supply: Sats::from(add_signed(u64::from(respent.supply), c.respent_supply)),
            output_events: u64::from(c.respent_output_events),
            input_events: u64::from(c.respent_input_events),
            active: u64::from(c.respent_active),
        };
        *exposed = ReuseState {
            funded: add_signed(exposed.funded, i64::from(c.exposed_funded)),
            total: add_signed(exposed.total, i64::from(c.exposed_total)),
            supply: Sats::from(add_signed(u64::from(exposed.supply), c.exposed_supply)),
            output_events: u64::from(c.exposed_output_events),
            input_events: u64::from(c.exposed_input_events),
            active: u64::from(c.exposed_active),
        };
        *flows = ExposureFlows {
            inflow: Sats::from(c.inflow),
            never_spent,
        };
        for (slot, &delta) in last_signed.0.iter_mut().zip(&self.last_signed) {
            *slot = add_signed(*slot, delta);
        }
    }
}

/// Snapshot of one band's stock fields before a block in a partition.
#[derive(Clone, Copy, Default)]
pub(super) struct BandStock {
    pub addr_count: u64,
    pub utxo_count: u64,
    pub value: u64,
    pub cap_raw: u128,
    pub exposed_count: u64,
    pub exposed_supply: u64,
}

impl BandStock {
    pub(super) fn capture(state: &AddrCohortState) -> Self {
        Self {
            addr_count: state.addr_count,
            utxo_count: state.inner.supply.utxo_count,
            value: u64::from(state.inner.supply.value),
            cap_raw: state.inner.realized.cap_raw().inner(),
            exposed_count: state.exposed_count,
            exposed_supply: u64::from(state.exposed_supply),
        }
    }
}

/// Per-block delta for one balance band (`0..15`).
#[derive(Clone, Copy, Default)]
pub(super) struct BandBlockDelta {
    pub addr_count: i32,
    pub utxo_count: i32,
    pub exposed_count: i32,
    pub value: i64,
    pub exposed_supply: i64,
    pub sent: u64,
    pub cap_delta: i128,
    pub profit_raw: u128,
    pub loss_raw: u128,
}

impl BandBlockDelta {
    pub(super) const ZERO: Self = Self {
        addr_count: 0,
        utxo_count: 0,
        exposed_count: 0,
        value: 0,
        exposed_supply: 0,
        sent: 0,
        cap_delta: 0,
        profit_raw: 0,
        loss_raw: 0,
    };

    pub(super) fn is_zero(&self) -> bool {
        self.addr_count == 0
            && self.utxo_count == 0
            && self.exposed_count == 0
            && self.value == 0
            && self.exposed_supply == 0
            && self.sent == 0
            && self.cap_delta == 0
            && self.profit_raw == 0
            && self.loss_raw == 0
    }

    pub(super) fn add_assign(&mut self, rhs: &Self) {
        self.addr_count += rhs.addr_count;
        self.utxo_count += rhs.utxo_count;
        self.exposed_count += rhs.exposed_count;
        self.value += rhs.value;
        self.exposed_supply += rhs.exposed_supply;
        self.sent += rhs.sent;
        self.cap_delta += rhs.cap_delta;
        self.profit_raw += rhs.profit_raw;
        self.loss_raw += rhs.loss_raw;
    }
}

/// All 15 balance bands' deltas for one block in a Pass 3 time slice.
#[derive(Clone, Copy)]
pub(super) struct BandsBlockDelta(pub [BandBlockDelta; BANDS]);

impl Default for BandsBlockDelta {
    fn default() -> Self {
        Self::ZERO
    }
}

impl BandsBlockDelta {
    pub(super) const ZERO: Self = Self([BandBlockDelta::ZERO; BANDS]);

    pub(super) fn apply_to(&self, range: &mut AmountRange<AddrCohortState>) {
        for (state, delta) in range.iter_mut().zip(&self.0) {
            if !delta.is_zero() {
                state.addr_count = add_signed(state.addr_count, i64::from(delta.addr_count));
                state.exposed_count =
                    add_signed(state.exposed_count, i64::from(delta.exposed_count));
                state.exposed_supply = Sats::from(add_signed(
                    u64::from(state.exposed_supply),
                    delta.exposed_supply,
                ));
                state.inner.supply.utxo_count =
                    add_signed(state.inner.supply.utxo_count, i64::from(delta.utxo_count));
                state.inner.supply.value =
                    Sats::from(add_signed(u64::from(state.inner.supply.value), delta.value));
                state.inner.sent += Sats::from(delta.sent);
                state.inner.realized.apply_delta(
                    delta.cap_delta,
                    CentsSats::new(delta.profit_raw),
                    CentsSats::new(delta.loss_raw),
                );
            }
        }
    }
}

/// Per-slice in-RAM cross-partition accumulators for `never_spent` and balance `bands`,
/// populated under one lock per slice in Pass 2 and consumed chronologically in Pass 3.
pub(super) struct SharedSliceDeltas {
    pub(super) never_spent: Vec<YearSats<i64>>,
    pub(super) bands: Vec<BandsBlockDelta>,
}

impl SharedSliceDeltas {
    pub(super) fn new(len: usize) -> Self {
        Self {
            never_spent: vec![YearSats::default(); len],
            bands: vec![BandsBlockDelta::ZERO; len],
        }
    }
}

/// Signed per-bin exposed-balance delta (`16` bytes, cache-line friendly).
#[derive(Clone, Copy, Default)]
struct ExposedBinDelta {
    d_count: i32,
    d_sum: i64,
}

fn drain_dirty(
    dirty: &mut [u64],
    bins: &mut [ExposedBinDelta],
    mut on_bin: impl FnMut(u16, ExposedBinDelta),
) {
    for (word_idx, word) in dirty.iter_mut().enumerate() {
        let mut mask = *word;
        if mask == 0 {
            continue;
        }
        *word = 0;
        let base = word_idx << 6;
        while mask != 0 {
            let bit = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let bin = base + bit;
            let delta = mem::take(&mut bins[bin]);
            if delta.d_count != 0 || delta.d_sum != 0 {
                on_bin(bin as u16, delta);
            }
        }
    }
}

/// Per-block exposed-balance delta accumulator (`16 KiB` bins + `136 B` dirty bitmask)
/// held by each Pass 2 worker to aggregate all exposed moves per `(block, bin)` before spooling.
pub(super) struct ExposedBlockAcc {
    bins: Box<[ExposedBinDelta]>,
    dirty: [u64; EXPOSED_DIRTY_WORDS],
    any_dirty: bool,
}

impl ExposedBlockAcc {
    pub(super) fn new() -> Self {
        Self {
            bins: vec![ExposedBinDelta::default(); EXPOSED_BINS].into_boxed_slice(),
            dirty: [0; EXPOSED_DIRTY_WORDS],
            any_dirty: false,
        }
    }

    pub(super) fn add(&mut self, bin: u16, d_count: i32, d_sum: i64) {
        let idx = usize::from(bin);
        let slot = &mut self.bins[idx];
        slot.d_count += d_count;
        slot.d_sum = slot.d_sum.wrapping_add(d_sum);
        self.dirty[idx >> 6] |= 1u64 << (idx & 63);
        self.any_dirty = true;
    }

    /// Encodes all non-zero bin deltas for `h_off` into `out` and leaves `self` zeroed.
    pub(super) fn drain_encoded(&mut self, h_off: u16, out: &mut Vec<u8>) {
        if !self.any_dirty {
            return;
        }
        self.any_dirty = false;
        drain_dirty(&mut self.dirty, &mut self.bins, |bin, delta| {
            encode_exposed_delta(h_off, bin, delta.d_count, delta.d_sum, out);
        });
    }
}

/// Fixed-size (`~64.6 MiB`) direct-indexed exposed-balance accumulator for one `SLICE_LEN` time
/// slice in Pass 3. Avoids unbounded move vectors and sorting; each block's dirty bins are zeroed
/// in place as Pass 3 consumes them.
pub(super) struct ExposedSliceAcc {
    bins: Vec<ExposedBinDelta>,
    dirty: Vec<[u64; EXPOSED_DIRTY_WORDS]>,
}

impl ExposedSliceAcc {
    pub(super) fn new() -> Self {
        Self {
            bins: vec![ExposedBinDelta::default(); SLICE_LEN * EXPOSED_BINS],
            dirty: vec![[0; EXPOSED_DIRTY_WORDS]; SLICE_LEN],
        }
    }

    fn add(&mut self, h_off: usize, bin: usize, d_count: i32, d_sum: i64) {
        let slot = &mut self.bins[h_off * EXPOSED_BINS + bin];
        slot.d_count += d_count;
        slot.d_sum = slot.d_sum.wrapping_add(d_sum);
        self.dirty[h_off][bin >> 6] |= 1u64 << (bin & 63);
    }

    /// Applies and clears all dirty bin deltas for `h_off` into `exposed`.
    pub(super) fn drain_block_into(&mut self, h_off: usize, exposed: &mut ExposedBalances) {
        let row = &mut self.bins[h_off * EXPOSED_BINS..(h_off + 1) * EXPOSED_BINS];
        drain_dirty(&mut self.dirty[h_off], row, |bin, delta| {
            exposed.apply_delta(bin, delta.d_count, delta.d_sum);
        });
    }

    #[cfg(debug_assertions)]
    pub(super) fn is_empty(&self) -> bool {
        self.dirty
            .iter()
            .all(|words| words.iter().all(|&word| word == 0))
    }
}

fn encode_exposed_delta(h_off: u16, bin: u16, d_count: i32, d_sum: i64, out: &mut Vec<u8>) {
    let mut rec = [0u8; 16];
    rec[0..2].copy_from_slice(&h_off.to_le_bytes());
    rec[2..4].copy_from_slice(&bin.to_le_bytes());
    rec[4..8].copy_from_slice(&d_count.to_le_bytes());
    rec[8..16].copy_from_slice(&d_sum.to_le_bytes());
    out.extend_from_slice(&rec);
}

/// Unlinked `F_NOCACHE` temporary file with 16 KiB-aligned buffered writes, shared by Pass 1
/// partition spools and Pass 2 exposed time-slice spools.
pub(super) struct SpoolWriter {
    file: File,
    pub(super) buf: Vec<u8>,
}

impl SpoolWriter {
    pub(super) fn new(dir: &Path) -> io::Result<Self> {
        let file = tempfile_in(dir)?;
        set_page_cache(&file, false);
        Ok(Self {
            file,
            buf: Vec::new(),
        })
    }

    pub(super) fn flush_aligned(&mut self, max_buf: usize) -> io::Result<()> {
        let aligned = self.buf.len() & !(SPOOL_ALIGN_BYTES - 1);
        if aligned > 0 {
            self.file.write_all(&self.buf[..aligned])?;
            let rem = self.buf.len() - aligned;
            self.buf.copy_within(aligned.., 0);
            self.buf.truncate(rem);
            self.buf.shrink_to(max_buf);
        }
        Ok(())
    }

    pub(super) fn into_file(mut self) -> io::Result<File> {
        if !self.buf.is_empty() {
            self.file.write_all(&self.buf)?;
            self.buf = Vec::new();
        }
        Ok(self.file)
    }

    fn append_bytes(&mut self, payload: &[u8]) -> io::Result<()> {
        self.buf.extend_from_slice(payload);
        if self.buf.len() >= SLICE_FLUSH_THRESHOLD {
            self.flush_aligned(SLICE_FLUSH_THRESHOLD)?;
        }
        Ok(())
    }
}

/// One unlinked `F_NOCACHE` temporary file per `SLICE_LEN`-block time slice, accumulating Pass 2
/// cross-partition exposed-balance bin deltas (`16 B` each) for Pass 3's sequential emission.
pub(super) struct TimeSliceSpools {
    slices: Vec<Mutex<SpoolWriter>>,
}

impl TimeSliceSpools {
    pub(super) fn new(dir: &Path, num_slices: usize) -> Result<Self> {
        let mut slices = Vec::with_capacity(num_slices);
        for slice in 0..num_slices {
            let writer = SpoolWriter::new(dir).map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!(
                        "create bulk time-slice spool {slice} in {}: {err}",
                        dir.display()
                    ),
                )
            })?;
            slices.push(Mutex::new(writer));
        }
        Ok(Self { slices })
    }

    pub(super) fn append_exposed(&self, slice: usize, payload: &[u8]) -> io::Result<()> {
        if payload.is_empty() {
            return Ok(());
        }
        debug_assert!(payload.len().is_multiple_of(16));
        self.slices[slice].lock().append_bytes(payload)
    }

    /// Flushes all per-slice tail buffers in parallel and returns the underlying tempfiles.
    pub(super) fn into_files(self) -> io::Result<Vec<File>> {
        self.slices
            .into_par_iter()
            .map(|writer| writer.into_inner().into_file())
            .collect()
    }
}

/// Reads all `16 B` exposed-balance delta records from `file` into `exposed`, then drops `file`.
pub(super) fn read_exposed_file(
    mut file: File,
    slice_len: usize,
    exposed: &mut ExposedSliceAcc,
    read_buf: &mut [u8],
) -> io::Result<()> {
    let len = file.stream_position()?;
    if len == 0 {
        return Ok(());
    }
    debug_assert!(len.is_multiple_of(16));
    debug_assert!(read_buf.len().is_multiple_of(16));
    set_page_cache(&file, true);
    file.seek(SeekFrom::Start(0))?;

    let mut remaining = len;
    while remaining > 0 {
        let to_read =
            usize::try_from(remaining).map_or(read_buf.len(), |r| r.min(read_buf.len()));
        file.read_exact(&mut read_buf[..to_read])?;
        decode_exposed_records(&read_buf[..to_read], exposed, slice_len);
        remaining -= to_read as u64;
    }
    Ok(())
}

fn decode_exposed_records(bytes: &[u8], out: &mut ExposedSliceAcc, slice_len: usize) {
    debug_assert!(bytes.len().is_multiple_of(16));
    for rec in bytes.as_chunks::<16>().0 {
        let h_off = u16::from_le_bytes([rec[0], rec[1]]) as usize;
        let bin = u16::from_le_bytes([rec[2], rec[3]]) as usize;
        let d_count = i32::from_le_bytes([rec[4], rec[5], rec[6], rec[7]]);
        let d_sum = i64::from_le_bytes([
            rec[8], rec[9], rec[10], rec[11], rec[12], rec[13], rec[14], rec[15],
        ]);
        debug_assert!(h_off < slice_len);
        debug_assert!(bin < EXPOSED_BINS);
        out.add(h_off, bin, d_count, d_sum);
    }
}
