use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};

use bitview_primitives::{TxOutIndex, TypeIndex};
use bitview_error::Result;
use bitview_store::Store;
use bitview_primitives::{OutputType, Sats, StoreValue, TxIndex};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use tracing::{debug, info};
use vecdb::{Bytes, OverflowVecValue, ReadableVec, VecIndex};

use super::{
    bulk::{TempDirGuard, open_nocache_rw, remove_if_exists, stream_fixed_records},
    utxo::{LARGE, Utxo, UtxoKey},
};
use crate::{Lengths, Vecs};

/// 4-way cache-line bucket (4 x 16 B = 64 B).
const WAYS: usize = 4;
/// Default table size for mainnet from-zero sync: 2^26 buckets x 4 ways = 268,435,456 slots
/// (4.00 GiB resident up front; holds up to ~241M live UTXOs at 90% load vs ~188M mainnet peak
/// today). Grows dynamically (26 -> 27 -> ...) if live count ever exceeds 90% load.
const DEFAULT_BUCKET_BITS: u32 = 26;
/// Bits stored in `rem` inside each 16-byte slot (covers `64 - bucket_bits` for all `bucket_bits >= 25`).
const REM_BITS: u32 = 39;
const REM_MASK: u64 = (1u64 << REM_BITS) - 1;
const _: () = assert!(DEFAULT_BUCKET_BITS + REM_BITS >= 64);
const WHICH_SHIFT: u32 = 39;
const WHICH_BIT: u64 = 1u64 << WHICH_SHIFT;
const VOUT_SHIFT: u32 = 40;
const TYPE_SHIFT: u32 = 56;
const TYPE_MASK: u64 = 0xFu64 << TYPE_SHIFT;
const TXOUT_HI_SHIFT: u32 = 60;
const MAX_TXOUT_INLINE: u64 = 1u64 << 36;
/// Bits of `lo` that uniquely identify `(rem, which_hash, vout16)`.
const KEY_TAG_MASK: u64 = REM_MASK | WHICH_BIT | (0xFFFFu64 << VOUT_SHIFT);

const MAX_KICKS: usize = 512;
const STASH_GROW_THRESHOLD: usize = 64;
const DRAIN_PARTITIONS: usize = 16;

/// 16-byte quotiented Cuckoo UTXO slot:
/// - `lo`: `rem` (0..39) | `which_hash` (39) | `vout16` (40..56) | `output_type + 1` (56..60, 0 = empty) | `txout_hi` (60..64)
/// - `hi`: `txout_lo` (0..32) | `compact_value` (32..64)
#[derive(Clone, Copy)]
#[repr(C)]
struct Slot {
    lo: u64,
    hi: u64,
}

const _: () = assert!(size_of::<Slot>() == 16);

impl Slot {
    const EMPTY: Self = Self { lo: 0, hi: 0 };

    fn new(
        rem: u64,
        which: u64,
        vout16: u16,
        output_type: OutputType,
        txout_index: u64,
        compact_value: u32,
    ) -> Self {
        debug_assert!(rem <= REM_MASK);
        debug_assert!(which <= 1);
        debug_assert!(txout_index < MAX_TXOUT_INLINE);
        let type_tag = u64::from(output_type as u8 + 1);
        debug_assert!((1..=15).contains(&type_tag));
        let lo = rem
            | (which << WHICH_SHIFT)
            | (u64::from(vout16) << VOUT_SHIFT)
            | (type_tag << TYPE_SHIFT)
            | ((txout_index >> 32) << TXOUT_HI_SHIFT);
        let hi = (txout_index as u32 as u64) | (u64::from(compact_value) << 32);
        Self { lo, hi }
    }

    fn is_occupied(self) -> bool {
        (self.lo & TYPE_MASK) != 0
    }

    fn rem(self) -> u64 {
        self.lo & REM_MASK
    }

    fn which(self) -> u64 {
        (self.lo >> WHICH_SHIFT) & 1
    }

    fn vout16(self) -> u16 {
        ((self.lo >> VOUT_SHIFT) & 0xFFFF) as u16
    }

    fn output_type(self) -> OutputType {
        let raw = (((self.lo >> TYPE_SHIFT) & 0xF) - 1) as u8;
        OutputType::from_bytes(&[raw]).expect("valid cuckoo output type")
    }

    fn txout_index(self) -> u64 {
        (self.hi & 0xFFFF_FFFF) | ((self.lo >> TXOUT_HI_SHIFT) << 32)
    }

    fn compact_value(self) -> u32 {
        (self.hi >> 32) as u32
    }

    fn flipped_which(self) -> Self {
        Self {
            lo: self.lo ^ WHICH_BIT,
            hi: self.hi,
        }
    }
}

#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Bucket([Slot; WAYS]);

const _: () = assert!(size_of::<Bucket>() == 64);

impl Bucket {
    const EMPTY: Self = Self([Slot::EMPTY; WAYS]);
}

#[derive(Clone, Copy)]
struct StashEntry {
    txout_index: u64,
    output_type: OutputType,
    compact_value: u32,
}

struct SpilledUtxo {
    txout: u64,
    key: UtxoKey,
    output_type: OutputType,
    type_index: TypeIndex,
    compact_value: u32,
}

fn mix1(vout16: u16) -> u64 {
    u64::from(vout16).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

fn delta_hash(rem: u64, vout16: u16, mask: u64) -> u64 {
    ((rem.wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (rem >> 19)
        ^ u64::from(vout16).wrapping_mul(0x94D0_49BB_1331_11EB))
        & mask)
        | 1
}

fn reconstruct_key(bucket_idx: usize, slot: Slot, bits: u32, mask: u64) -> UtxoKey {
    let rem = slot.rem();
    let vout16 = slot.vout16();
    let h1 = if slot.which() == 0 {
        bucket_idx as u64
    } else {
        (bucket_idx as u64) ^ delta_hash(rem, vout16, mask)
    };
    let low = (h1 ^ mix1(vout16)) & mask;
    let prefix = (rem << bits) | low;
    UtxoKey::from_parts(prefix, vout16)
}

/// Full-RAM 16 B/slot quotiented 2-choice 4-way Cuckoo UTXO table active only during from-zero
/// `h2i_deferred` Pass 1.
///
/// Eliminates all Fjall `utxos` reads, writes, tombstones, and compactions during Pass 1 while
/// growing dynamically (never a fixed cap) and draining into Fjall `utxos` in sorted bottom-level
/// order once Pass 1 finishes.
pub(super) struct CuckooUtxos {
    buckets: Vec<Bucket>,
    bucket_bits: u32,
    mask: u64,
    live: usize,
    grow_threshold: usize,
    /// Rare non-address outputs (`P2MS`, `UnknownScript`, `EmptyScript`) needing `type_index`
    /// during Pass 1 for legacy sigop / post-quantum lookups.
    script_types: FxHashMap<UtxoKey, TypeIndex>,
    /// Large values (`>= 2^31` sats) that overflow compact `u32`.
    large_values: FxHashMap<UtxoKey, Sats>,
    /// Overflow stash for keys whose txout exceeds inline bits or a failed kick chain.
    stash: FxHashMap<UtxoKey, StashEntry>,
    kick_rng: u64,
}

impl CuckooUtxos {
    pub(super) fn new() -> Self {
        let num_buckets = 1usize << DEFAULT_BUCKET_BITS;
        let cap = num_buckets * WAYS;
        let grow_threshold = (cap * 9) / 10;
        Self {
            buckets: vec![Bucket::EMPTY; num_buckets],
            bucket_bits: DEFAULT_BUCKET_BITS,
            mask: (num_buckets - 1) as u64,
            live: 0,
            grow_threshold,
            script_types: FxHashMap::default(),
            large_values: FxHashMap::default(),
            stash: FxHashMap::default(),
            kick_rng: 0x243F_6A88_85A3_08D3,
        }
    }

    fn hashes(&self, prefix: u64, vout16: u16) -> (usize, usize, u64) {
        let rem = prefix >> self.bucket_bits;
        let low = prefix & self.mask;
        let h1 = (low ^ mix1(vout16)) & self.mask;
        let h2 = h1 ^ delta_hash(rem, vout16, self.mask);
        (h1 as usize, h2 as usize, rem)
    }

    fn find_in_buckets(&self, h1: usize, h2: usize, rem: u64, vout16: u16) -> Option<(usize, usize)> {
        let tag0 = rem | (u64::from(vout16) << VOUT_SHIFT);
        for (way, slot) in self.buckets[h1].0.iter().enumerate() {
            if slot.is_occupied() && (slot.lo & KEY_TAG_MASK) == tag0 {
                return Some((h1, way));
            }
        }
        let tag1 = tag0 | WHICH_BIT;
        for (way, slot) in self.buckets[h2].0.iter().enumerate() {
            if slot.is_occupied() && (slot.lo & KEY_TAG_MASK) == tag1 {
                return Some((h2, way));
            }
        }
        None
    }

    fn find(&self, prefix: u64, vout16: u16) -> Option<(usize, usize)> {
        let (h1, h2, rem) = self.hashes(prefix, vout16);
        self.find_in_buckets(h1, h2, rem, vout16)
    }

    pub(super) fn get(&self, key: &UtxoKey) -> Option<Utxo> {
        let (prefix, vout16) = key.split();
        if let Some((bucket_idx, way)) = self.find(prefix, vout16) {
            return Some(self.slot_to_utxo(key, self.buckets[bucket_idx].0[way]));
        }
        self.stash.get(key).map(|e| {
            let type_index = self.type_index_for(key, e.output_type);
            Utxo::from_parts_compact(
                TxIndex::ZERO,
                TxOutIndex::from(e.txout_index),
                e.output_type,
                type_index,
                e.compact_value,
            )
        })
    }

    fn type_index_for(&self, key: &UtxoKey, output_type: OutputType) -> TypeIndex {
        if output_type.is_addr() {
            TypeIndex::from(0u32)
        } else {
            self.script_types
                .get(key)
                .copied()
                .unwrap_or(TypeIndex::from(0u32))
        }
    }

    fn slot_to_utxo(&self, key: &UtxoKey, slot: Slot) -> Utxo {
        let output_type = slot.output_type();
        let type_index = self.type_index_for(key, output_type);
        Utxo::from_parts_compact(
            TxIndex::ZERO,
            TxOutIndex::from(slot.txout_index()),
            output_type,
            type_index,
            slot.compact_value(),
        )
    }

    pub(super) fn get_large_value(&self, key: &UtxoKey) -> Option<Sats> {
        self.large_values.get(key).copied()
    }

    pub(super) fn insert(
        &mut self,
        key: UtxoKey,
        txout_index: TxOutIndex,
        output_type: OutputType,
        type_index: TypeIndex,
        value: Sats,
    ) {
        let compact_value = value.to_compact().unwrap_or(LARGE);
        let txout = u64::from(txout_index);
        if self.live >= self.grow_threshold {
            self.grow_and_rehash();
        }
        if let Some((old_ot, old_cv)) = self.insert_raw(key, txout, output_type, compact_value) {
            if old_cv == LARGE && compact_value != LARGE {
                self.large_values.remove(&key);
            }
            if !old_ot.is_addr() && output_type.is_addr() {
                self.script_types.remove(&key);
            }
        }
        if compact_value == LARGE {
            self.large_values.insert(key, value);
        }
        if !output_type.is_addr() {
            self.script_types.insert(key, type_index);
        }
    }

    /// Inserts or updates a slot in the bucket table or stash, returning the previous
    /// `(output_type, compact_value)` only when an existing live key was overwritten (e.g., BIP30).
    fn insert_raw(
        &mut self,
        key: UtxoKey,
        txout: u64,
        output_type: OutputType,
        compact_value: u32,
    ) -> Option<(OutputType, u32)> {
        if txout >= MAX_TXOUT_INLINE {
            return self
                .stash
                .insert(
                    key,
                    StashEntry {
                        txout_index: txout,
                        output_type,
                        compact_value,
                    },
                )
                .map(|e| (e.output_type, e.compact_value));
        }

        let (prefix, vout16) = key.split();
        let (h1, h2, rem) = self.hashes(prefix, vout16);

        let replaced = if !self.stash.is_empty() {
            self.stash
                .remove(&key)
                .map(|e| (e.output_type, e.compact_value))
        } else {
            None
        };

        // 1. Update in place if key already exists (e.g., BIP30 duplicate coinbase).
        if replaced.is_none()
            && let Some((bucket_idx, way)) = self.find_in_buckets(h1, h2, rem, vout16)
        {
            let slot = &mut self.buckets[bucket_idx].0[way];
            let old = (slot.output_type(), slot.compact_value());
            *slot = Slot::new(rem, slot.which(), vout16, output_type, txout, compact_value);
            return Some(old);
        }

        // 2. Direct placement into first empty slot of h1 or h2.
        for slot in &mut self.buckets[h1].0 {
            if !slot.is_occupied() {
                *slot = Slot::new(rem, 0, vout16, output_type, txout, compact_value);
                self.live += 1;
                return replaced;
            }
        }
        for slot in &mut self.buckets[h2].0 {
            if !slot.is_occupied() {
                *slot = Slot::new(rem, 1, vout16, output_type, txout, compact_value);
                self.live += 1;
                return replaced;
            }
        }

        // 3. Cuckoo random-walk displacement (up to MAX_KICKS).
        let mut cur_bucket = h1;
        let mut cur_slot = Slot::new(rem, 0, vout16, output_type, txout, compact_value);
        for _ in 0..MAX_KICKS {
            self.kick_rng = self
                .kick_rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let way = ((self.kick_rng >> 62) as usize) & (WAYS - 1);
            let evicted = self.buckets[cur_bucket].0[way];
            self.buckets[cur_bucket].0[way] = cur_slot;

            let alt_bucket = (cur_bucket as u64
                ^ delta_hash(evicted.rem(), evicted.vout16(), self.mask))
                as usize;
            let moved = evicted.flipped_which();
            for slot in &mut self.buckets[alt_bucket].0 {
                if !slot.is_occupied() {
                    *slot = moved;
                    self.live += 1;
                    return replaced;
                }
            }
            cur_bucket = alt_bucket;
            cur_slot = moved;
        }

        // Kick loop hit MAX_KICKS: place displaced entry into stash, and grow if stash fills.
        let displaced_key = reconstruct_key(cur_bucket, cur_slot, self.bucket_bits, self.mask);
        self.stash.insert(
            displaced_key,
            StashEntry {
                txout_index: cur_slot.txout_index(),
                output_type: cur_slot.output_type(),
                compact_value: cur_slot.compact_value(),
            },
        );
        if self.stash.len() >= STASH_GROW_THRESHOLD {
            self.grow_and_rehash();
        }
        replaced
    }

    /// Doubles the bucket table and rehashes all live entries + stash. Holds both the old and new
    /// tables transiently during the rehash (4 + 8 = 12 GiB on the first growth from 2^26 to 2^27,
    /// which exceeds the 12 GB process peak ceiling; at ~161M mainnet UTXOs vs the 241.6M 90%
    /// threshold, growth is years away, so keeping dynamic growth avoids a hard cap without adding
    /// steady-state spill complexity).
    fn grow_and_rehash(&mut self) {
        let new_bits = self.bucket_bits + 1;
        let t = Instant::now();
        let old_buckets = std::mem::replace(
            &mut self.buckets,
            vec![Bucket::EMPTY; 1usize << new_bits],
        );
        let old_bits = self.bucket_bits;
        let old_mask = self.mask;
        let old_stash = std::mem::take(&mut self.stash);

        self.bucket_bits = new_bits;
        self.mask = ((1usize << new_bits) - 1) as u64;
        self.grow_threshold = ((1usize << new_bits) * WAYS * 9) / 10;
        self.live = 0;

        for (b_idx, bucket) in old_buckets.into_iter().enumerate() {
            for slot in bucket.0 {
                if !slot.is_occupied() {
                    continue;
                }
                let key = reconstruct_key(b_idx, slot, old_bits, old_mask);
                self.insert_raw(
                    key,
                    slot.txout_index(),
                    slot.output_type(),
                    slot.compact_value(),
                );
            }
        }
        for (key, e) in old_stash {
            self.insert_raw(key, e.txout_index, e.output_type, e.compact_value);
        }
        info!(
            "CuckooUtxos grew 2^{old_bits} -> 2^{new_bits} buckets (live={}, stash={}) in {:.2?}",
            self.live,
            self.stash.len(),
            t.elapsed()
        );
    }

    pub(super) fn remove(&mut self, key: &UtxoKey) -> bool {
        let (prefix, vout16) = key.split();
        if let Some((bucket_idx, way)) = self.find(prefix, vout16) {
            let slot = self.buckets[bucket_idx].0[way];
            self.buckets[bucket_idx].0[way] = Slot::EMPTY;
            self.live -= 1;
            self.remove_side_entries(key, slot.output_type(), slot.compact_value());
            return true;
        }
        if !self.stash.is_empty()
            && let Some(entry) = self.stash.remove(key)
        {
            self.remove_side_entries(key, entry.output_type, entry.compact_value);
            return true;
        }
        false
    }

    fn remove_side_entries(&mut self, key: &UtxoKey, output_type: OutputType, compact_value: u32) {
        if compact_value == LARGE {
            self.large_values.remove(key);
        }
        if !output_type.is_addr() {
            self.script_types.remove(key);
        }
    }

    /// Drains all live UTXOs into empty Fjall `entries` + `large_values` stores in strictly sorted
    /// bottom-level order, attaching exact `tx_index` from `vecs.transactions.first_txout_index`
    /// while freeing the 4.00 GiB Cuckoo table before sorting so drain stays below Pass 1 peak RAM.
    ///
    /// Callers must hold `exit.lock()`.
    pub(super) fn drain_into_stores(
        self,
        tmp_parent: &Path,
        vecs: &Vecs,
        lengths: &Lengths,
        entries_store: &Store<UtxoKey, Utxo>,
        large_store: &Store<UtxoKey, Sats>,
    ) -> Result<()> {
        let total = Instant::now();
        let live_total = self.live + self.stash.len();
        if live_total == 0 {
            return Ok(());
        }

        let tmp = TempDirGuard::create(tmp_parent, "cuckoo_drain_tmp")?;

        let total_txouts = u64::from(lengths.txout_index).max(1);
        let part_width = total_txouts.div_ceil(DRAIN_PARTITIONS as u64).max(1);

        // Step 1: Spill all live entries partitioned by txout_index (24 B/record) into 16
        // F_NOCACHE files, then drop the 4.00 GiB bucket array immediately.
        let txout_paths: Vec<PathBuf> = (0..DRAIN_PARTITIONS)
            .map(|p| tmp.path().join(format!("txout_{p:02}.bin")))
            .collect();
        let mut txout_writers: Vec<BufWriter<File>> = txout_paths
            .iter()
            .map(|p| open_nocache_rw(p).map(|f| BufWriter::with_capacity(256 * 1024, f)))
            .collect::<std::io::Result<_>>()?;

        let mut rec24 = [0u8; 24];
        for (b_idx, bucket) in self.buckets.iter().enumerate() {
            for slot in bucket.0 {
                if !slot.is_occupied() {
                    continue;
                }
                let key = reconstruct_key(b_idx, slot, self.bucket_bits, self.mask);
                let txout = slot.txout_index();
                let ot = slot.output_type();
                let ti = self.type_index_for(&key, ot);
                let cv = slot.compact_value();
                pack_spill_rec(&mut rec24, &key, txout, ot, ti, cv);
                let p = ((txout / part_width) as usize).min(DRAIN_PARTITIONS - 1);
                txout_writers[p].write_all(&rec24)?;
            }
        }
        for (key, e) in &self.stash {
            let ti = self.type_index_for(key, e.output_type);
            pack_spill_rec(
                &mut rec24,
                key,
                e.txout_index,
                e.output_type,
                ti,
                e.compact_value,
            );
            let p = ((e.txout_index / part_width) as usize).min(DRAIN_PARTITIONS - 1);
            txout_writers[p].write_all(&rec24)?;
        }
        for mut w in txout_writers {
            w.flush()?;
        }

        let large_values = self.large_values;
        // Free the 4.00 GiB Cuckoo table before sorting the txout/key partitions (late txout
        // partitions hold more surviving UTXOs than early ones, so drain stays below Pass 1 peak).
        drop(self.buckets);
        drop(self.script_types);
        drop(self.stash);
        debug!(
            "CuckooUtxos spilled {live_total} live UTXOs to {DRAIN_PARTITIONS} txout partitions in {:.2?}",
            total.elapsed()
        );

        // Step 2: Walk `first_txout_index` sequentially across all 16 txout partitions to attach
        // exact `tx_index`, emitting 28-byte `(UtxoKey, Utxo)` records into 16 UtxoKey-prefix
        // partitions.
        let key_paths: Vec<PathBuf> = (0..DRAIN_PARTITIONS)
            .map(|p| tmp.path().join(format!("key_{p:02}.bin")))
            .collect();
        let mut key_writers: Vec<BufWriter<File>> = key_paths
            .iter()
            .map(|p| open_nocache_rw(p).map(|f| BufWriter::with_capacity(256 * 1024, f)))
            .collect::<std::io::Result<_>>()?;

        let total_txs = lengths.tx_index.to_usize();
        let mut first_txout_cursor = vecs
            .transactions
            .first_txout_index
            .bounded_cursor_at(0, total_txs);
        let mut cur_tx: usize = 0;
        let mut cur_first: u64 = first_txout_cursor.next().map_or(0, u64::from);
        let mut next_first: u64 = if total_txs > 1 {
            first_txout_cursor.next().map_or(u64::MAX, u64::from)
        } else {
            u64::MAX
        };

        let mut part_recs: Vec<SpilledUtxo> = Vec::new();
        let mut read_buf = vec![0u8; 1024 * 1024];
        let mut rec28 = [0u8; 28];

        for (p, path) in txout_paths.iter().enumerate() {
            part_recs.clear();
            let file_len = fs::metadata(path)?.len() as usize;
            if file_len == 0 {
                remove_if_exists(path)?;
                continue;
            }
            let count = file_len / 24;
            part_recs.reserve(count);
            stream_fixed_records(path, 24, &mut read_buf, |chunk| {
                let key = UtxoKey::from_store_bytes(chunk[0..10].try_into().unwrap());
                let txout = u64::from_le_bytes([
                    chunk[10], chunk[11], chunk[12], chunk[13], chunk[14], 0, 0, 0,
                ]);
                let output_type =
                    OutputType::from_bytes(&chunk[15..16]).expect("spilled output type");
                let type_index =
                    TypeIndex::from(u32::from_le_bytes(chunk[16..20].try_into().unwrap()));
                let compact_value = u32::from_le_bytes(chunk[20..24].try_into().unwrap());
                part_recs.push(SpilledUtxo {
                    txout,
                    key,
                    output_type,
                    type_index,
                    compact_value,
                });
                Ok(())
            })?;
            remove_if_exists(path)?;
            part_recs.par_sort_unstable_by_key(|rec| rec.txout);

            for rec in &part_recs {
                while rec.txout >= next_first {
                    cur_tx += 1;
                    cur_first = next_first;
                    next_first = first_txout_cursor.next().map_or(u64::MAX, u64::from);
                }
                debug_assert!(rec.txout >= cur_first && rec.txout < next_first);
                let utxo = Utxo::from_parts_compact(
                    TxIndex::from(cur_tx as u32),
                    TxOutIndex::from(rec.txout),
                    rec.output_type,
                    rec.type_index,
                    rec.compact_value,
                );
                let kb = rec.key.to_store_bytes();
                let ub = utxo.to_store_bytes();
                rec28[0..10].copy_from_slice(&kb);
                rec28[10..28].copy_from_slice(&ub);
                let key_part = (kb[0] >> 4) as usize;
                key_writers[key_part].write_all(&rec28)?;
            }
            debug!("CuckooUtxos resolved tx_index for txout partition {p} ({count} UTXOs)");
        }
        drop(part_recs);
        for mut w in key_writers {
            w.flush()?;
        }

        // Step 3: Sort each UtxoKey-prefix partition in parallel and bulk-ingest straight into
        // Fjall `utxos.entries` in strict global key order (1.0x write amp, zero compactions).
        let mut ing = entries_store.start_bulk_ingestion()?;
        let mut sorted_entries: Vec<(UtxoKey, Utxo)> = Vec::new();
        for path in &key_paths {
            sorted_entries.clear();
            let file_len = fs::metadata(path)?.len() as usize;
            if file_len == 0 {
                remove_if_exists(path)?;
                continue;
            }
            sorted_entries.reserve(file_len / 28);
            stream_fixed_records(path, 28, &mut read_buf, |chunk| {
                let key = UtxoKey::from_store_bytes(chunk[0..10].try_into().unwrap());
                let utxo = Utxo::from_store_bytes(chunk[10..28].try_into().unwrap());
                sorted_entries.push((key, utxo));
                Ok(())
            })?;
            remove_if_exists(path)?;
            sorted_entries.par_sort_unstable_by_key(|&(k, _)| k);
            for &(k, u) in &sorted_entries {
                ing.write(k, u)?;
            }
        }
        ing.finish()?;

        // Step 4: Bulk-ingest surviving large values in sorted order.
        if !large_values.is_empty() {
            let mut large_vec: Vec<(UtxoKey, Sats)> = large_values.into_iter().collect();
            large_vec.par_sort_unstable_by_key(|&(k, _)| k);
            let mut ling = large_store.start_bulk_ingestion()?;
            for (k, v) in large_vec {
                ling.write(k, v)?;
            }
            ling.finish()?;
        }

        info!(
            "CuckooUtxos drained {live_total} live UTXOs to bottom-level Fjall in {:.2?}",
            total.elapsed()
        );
        Ok(())
    }
}

fn pack_spill_rec(
    out: &mut [u8; 24],
    key: &UtxoKey,
    txout: u64,
    ot: OutputType,
    ti: TypeIndex,
    compact_value: u32,
) {
    out[0..10].copy_from_slice(&key.to_store_bytes());
    out[10..15].copy_from_slice(&txout.to_le_bytes()[..5]);
    out[15] = ot as u8;
    out[16..20].copy_from_slice(&u32::from(ti).to_le_bytes());
    out[20..24].copy_from_slice(&compact_value.to_le_bytes());
}
