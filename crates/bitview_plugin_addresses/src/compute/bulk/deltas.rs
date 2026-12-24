use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    mem,
    path::Path,
};

use bitview_cohort::{AmountRange, AmountRangeId, VintageId};
use bitview_compute::unlinked_tempfile_in;
use bitview_error::Result;
use bitview_primitives::{CentsSats, Sats};
use parking_lot::Mutex;
use rayon::prelude::*;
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
const SLICE_FLUSH_THRESHOLD: usize = 256 * 1024;
pub(super) const EXPOSED_READ_BUF_BYTES: usize = 4 * 1024 * 1024;

pub(super) const YEARS: usize = VintageId::ALL.len();
pub(super) const BANDS: usize = AmountRangeId::ALL.len();
const _: () = assert!(YEARS <= u8::MAX as usize, "year index fits in u8");
const _: () = assert!(BANDS <= 16, "dirty_bands is u16");

const EXPOSED_DIRTY_WORDS: usize = EXPOSED_BINS.div_ceil(64);
const EXPOSED_BIN_BITS: u32 = 11;
const EXPOSED_BIN_MASK: u64 = (1 << EXPOSED_BIN_BITS) - 1;
const ESCAPE_BIN: usize = EXPOSED_BIN_MASK as usize;
const EXPOSED_COUNT_BITS: u32 = 5;
const EXPOSED_COUNT_SHIFT: u32 = EXPOSED_BIN_BITS;
const EXPOSED_COUNT_MASK: u64 = (1 << EXPOSED_COUNT_BITS) - 1;
const EXPOSED_COUNT_MIN: i32 = -(1 << (EXPOSED_COUNT_BITS - 1));
const EXPOSED_COUNT_MAX: i32 = (1 << (EXPOSED_COUNT_BITS - 1)) - 1;
const EXPOSED_SUM_BITS: u32 = 48;
const EXPOSED_SUM_SHIFT: u32 = EXPOSED_BIN_BITS + EXPOSED_COUNT_BITS;
const EXPOSED_SUM_MIN: i64 = -(1i64 << (EXPOSED_SUM_BITS - 1));
const EXPOSED_SUM_MAX: i64 = (1i64 << (EXPOSED_SUM_BITS - 1)) - 1;
const _: () = assert!(EXPOSED_BINS < ESCAPE_BIN, "escape tag outside bin range");
const _: () = assert!(EXPOSED_BIN_BITS + EXPOSED_COUNT_BITS + EXPOSED_SUM_BITS == 64);
const _: () = assert!(SLICE_LEN <= u16::MAX as usize, "block offset fits in u16");
const _: () = assert!(EXPOSED_BINS <= u16::MAX as usize, "bin count fits in u16");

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
    const ZERO: Self = Self {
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
    const ZERO: Self = Self([BandBlockDelta::ZERO; BANDS]);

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

    /// Encodes all non-zero bin deltas for `h_off` as one block frame (`4 B` header + `8 B`
    /// compact / `16 B` escape records) into `out` and leaves `self` zeroed.
    pub(super) fn drain_encoded(&mut self, h_off: u16, out: &mut Vec<u8>) {
        if !self.any_dirty {
            return;
        }
        self.any_dirty = false;
        let header_pos = out.len();
        out.extend_from_slice(&[0u8; 4]);
        let mut count = 0u16;
        drain_dirty(&mut self.dirty, &mut self.bins, |bin, delta| {
            encode_exposed_delta(bin, delta.d_count, delta.d_sum, out);
            count += 1;
        });
        if count == 0 {
            out.truncate(header_pos);
        } else {
            out[header_pos..header_pos + 2].copy_from_slice(&h_off.to_le_bytes());
            out[header_pos + 2..header_pos + 4].copy_from_slice(&count.to_le_bytes());
        }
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

fn encode_exposed_delta(bin: u16, d_count: i32, d_sum: i64, out: &mut Vec<u8>) {
    debug_assert!(usize::from(bin) < EXPOSED_BINS);
    if (EXPOSED_COUNT_MIN..=EXPOSED_COUNT_MAX).contains(&d_count)
        && (EXPOSED_SUM_MIN..=EXPOSED_SUM_MAX).contains(&d_sum)
    {
        let packed = u64::from(bin)
            | (((d_count as u64) & EXPOSED_COUNT_MASK) << EXPOSED_COUNT_SHIFT)
            | ((d_sum as u64) << EXPOSED_SUM_SHIFT);
        out.extend_from_slice(&packed.to_le_bytes());
    } else {
        let w0 = (ESCAPE_BIN as u64) | (u64::from(bin) << 16) | (u64::from(d_count as u32) << 32);
        let mut rec = [0u8; 16];
        rec[0..8].copy_from_slice(&w0.to_le_bytes());
        rec[8..16].copy_from_slice(&d_sum.to_le_bytes());
        out.extend_from_slice(&rec);
    }
}

/// Unlinked `F_NOCACHE` temporary file with 16 KiB-aligned buffered writes, shared by Pass 1
/// partition spools and Pass 2 exposed time-slice spools.
pub(super) struct SpoolWriter {
    file: File,
    pub(super) buf: Vec<u8>,
}

impl SpoolWriter {
    pub(super) fn new(dir: &Path) -> io::Result<Self> {
        let file = unlinked_tempfile_in(dir)?;
        set_page_cache(&file, false);
        Ok(Self {
            file,
            buf: Vec::new(),
        })
    }

    pub(super) fn flush_aligned(&mut self, max_cap: usize) -> io::Result<()> {
        let aligned = self.buf.len() & !(SPOOL_ALIGN_BYTES - 1);
        if aligned > 0 {
            self.file.write_all(&self.buf[..aligned])?;
            let rem = self.buf.len() - aligned;
            self.buf.copy_within(aligned.., 0);
            self.buf.truncate(rem);
            if self.buf.capacity() > max_cap {
                self.buf.shrink_to(max_cap);
            }
        }
        Ok(())
    }

    /// The bytes it has on disk.
    pub(super) fn written(&self) -> io::Result<u64> {
        (&self.file).stream_position()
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
            self.flush_aligned(SLICE_FLUSH_THRESHOLD * 2)?;
        }
        Ok(())
    }
}

/// Fails unless the spool just read to its end holds the `written` bytes, `carry` of them in no
/// record. A file cut between two records leaves no carry: only its length shows it.
pub(super) fn check_read_whole(
    name: &str,
    file: &mut File,
    written: u64,
    carry: usize,
) -> io::Result<()> {
    let read = file.stream_position()?;
    if (read, carry) == (written, 0) {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        format!("{name} spool cut short: {read} of {written} bytes, {carry} in no record"),
    ))
}

/// One unlinked `F_NOCACHE` temporary file per `SLICE_LEN`-block time slice, accumulating Pass 2
/// cross-partition exposed-balance bin deltas (block-framed `8 B` compact / `16 B` escape records)
/// for Pass 3's sequential emission.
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
        debug_assert!(payload.len().is_multiple_of(4));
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

/// Reads all block-framed exposed-balance delta records from `file` into `exposed`, then drops
/// `file`.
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
    debug_assert!(len.is_multiple_of(4));
    debug_assert!(read_buf.len() >= 16);
    set_page_cache(&file, true);
    file.seek(SeekFrom::Start(0))?;

    let mut carry = 0usize;
    let mut cur_h_off = 0usize;
    let mut remaining_in_block = 0u16;

    loop {
        let n = file.read(&mut read_buf[carry..])?;
        if n == 0 {
            check_read_whole("exposed slice", &mut file, len, carry)?;
            if remaining_in_block != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    format!(
                        "exposed slice spool ended mid-block ({remaining_in_block} records missing)"
                    ),
                ));
            }
            break;
        }
        let filled = carry + n;
        let consumed = decode_exposed_chunk(
            &read_buf[..filled],
            exposed,
            slice_len,
            &mut cur_h_off,
            &mut remaining_in_block,
        );
        carry = filled - consumed;
        if carry > 0 {
            read_buf.copy_within(consumed..filled, 0);
        }
    }
    Ok(())
}

fn decode_exposed_chunk(
    bytes: &[u8],
    out: &mut ExposedSliceAcc,
    slice_len: usize,
    cur_h_off: &mut usize,
    remaining_in_block: &mut u16,
) -> usize {
    let mut pos = 0usize;
    let len = bytes.len();

    loop {
        if *remaining_in_block == 0 {
            if len - pos < 4 {
                break;
            }
            let h_off = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
            let count = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]);
            debug_assert!(h_off < slice_len);
            debug_assert!(count > 0 && usize::from(count) <= EXPOSED_BINS);
            *cur_h_off = h_off;
            *remaining_in_block = count;
            pos += 4;
        }

        let h_off = *cur_h_off;
        let row = &mut out.bins[h_off * EXPOSED_BINS..(h_off + 1) * EXPOSED_BINS];
        let dirty = &mut out.dirty[h_off];

        while *remaining_in_block > 0 {
            if len - pos < 8 {
                return pos;
            }
            let w0 = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            let bin = (w0 & EXPOSED_BIN_MASK) as usize;
            let (target_bin, d_count, d_sum) = if bin < EXPOSED_BINS {
                pos += 8;
                (
                    bin,
                    i32::from((w0 as i16) >> EXPOSED_COUNT_SHIFT),
                    (w0 as i64) >> EXPOSED_SUM_SHIFT,
                )
            } else {
                debug_assert_eq!(bin, ESCAPE_BIN);
                if len - pos < 16 {
                    return pos;
                }
                let real_bin = usize::from((w0 >> 16) as u16);
                let d_count = (w0 >> 32) as i32;
                let d_sum = i64::from_le_bytes(bytes[pos + 8..pos + 16].try_into().unwrap());
                debug_assert!(real_bin < EXPOSED_BINS);
                pos += 16;
                (real_bin, d_count, d_sum)
            };
            let slot = &mut row[target_bin];
            slot.d_count += d_count;
            slot.d_sum = slot.d_sum.wrapping_add(d_sum);
            dirty[target_bin >> 6] |= 1u64 << (target_bin & 63);
            *remaining_in_block -= 1;
        }
    }

    pos
}
