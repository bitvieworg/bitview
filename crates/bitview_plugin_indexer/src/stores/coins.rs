//! Every unspent output, in memory, while the first sync reads the chain: what an input needs to
//! know about the output it spends, at 16 bytes an output.
//!
//! A two-choice cuckoo table of 64-byte buckets, in [`SHARDS`] parts that threads fill side by
//! side. A bucket's number holds part of its keys, so a slot stores only the rest, and any table
//! of [`FIRST_STRIPES`] stripes or more keeps every key whole.

use bitcoin::constants::WITNESS_SCALE_FACTOR;
use bitview_primitives::{OutputType, Sats, SigOps32, TxOutIndex, TypeIndex};
use rustc_hash::FxHashMap;
use vecdb::{Bytes, OverflowVecValue};

use super::utxo::{LARGE, UtxoKey};
use crate::processor::txout::is_single_sig;

const SHARD_BITS: u32 = 3;
pub const SHARDS: usize = 1 << SHARD_BITS;
/// The bits of a key left once its shard is known, beside its 16-bit vout.
const KEY_BITS: u32 = 64 - SHARD_BITS;
const WAYS: usize = 4;
/// A shard is so many stripes of 2^18 buckets: 16 MB each, any number of them.
const STRIPE_BITS: u32 = 18;
const STRIPE_MASK: u64 = (1 << STRIPE_BITS) - 1;
/// 2.15 GB for the eight shards: the fewest stripes that leave a key's rest its 39 bits. Pages
/// never touched take no memory.
const FIRST_STRIPES: u64 = 16;
/// A shard grows once this full. The table's own limit is near 97%.
const FULL_PERCENT: usize = 93;
/// Moves of one batch before the shard is taken to be too full. Under [`FULL_PERCENT`] a few
/// dozen settle it.
const MAX_ROUNDS: usize = 512;
/// How many lookups have their buckets on the way from memory at once.
const AHEAD: usize = 16;

const REST_BITS: u32 = 39;
const REST_MASK: u64 = (1 << REST_BITS) - 1;
const _: () = assert!(FIRST_STRIPES << REST_BITS >= 1 << (KEY_BITS - STRIPE_BITS));
/// Set when the slot sits in its key's second bucket.
const SECOND: u64 = 1 << REST_BITS;
const VOUT_SHIFT: u32 = 40;
/// The output's type plus one, so an occupied slot is never 0 here.
const TYPE_SHIFT: u32 = 56;
const TYPE_MASK: u64 = 0xF << TYPE_SHIFT;
/// The output number's bits past 32, its low ones being in `high`.
const TXOUT_SHIFT: u32 = 60;
const MAX_TXOUT: u64 = 1 << 36;
/// The bits that tell a key from the others of its bucket.
const TAG_MASK: u64 = REST_MASK | SECOND | (0xFFFF << VOUT_SHIFT);

/// An unspent output.
#[derive(Clone, Copy)]
pub struct Coin {
    pub txout_index: TxOutIndex,
    pub value: Sats,
    pub output_type: OutputType,
    pub script: Script,
}

/// What a spend reads of an output's script. For an address it follows from the type, and the
/// address's number isn't known yet: 0.
#[derive(Clone, Copy)]
pub struct Script {
    pub type_index: TypeIndex,
    pub legacy_sigop_cost: SigOps32,
    pub is_post_quantum: bool,
}

impl Script {
    fn of_address(output_type: OutputType) -> Self {
        let executed = usize::from(is_single_sig(output_type));
        Self {
            type_index: TypeIndex::from(0u32),
            legacy_sigop_cost: SigOps32::from(executed * WITNESS_SCALE_FACTOR),
            is_post_quantum: false,
        }
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Slot {
    /// The key's rest, which bucket, the vout, the type and the output number's top.
    low: u64,
    /// The output number's low 32 bits, then the compact value.
    high: u64,
}

impl Slot {
    const EMPTY: Self = Self { low: 0, high: 0 };

    fn is_occupied(self) -> bool {
        self.low & TYPE_MASK != 0
    }

    fn vout(self) -> u16 {
        (self.low >> VOUT_SHIFT) as u16
    }

    fn txout_index(self) -> TxOutIndex {
        TxOutIndex::from((self.high & 0xFFFF_FFFF) | ((self.low >> TXOUT_SHIFT) << 32))
    }

    fn output_type(self) -> OutputType {
        let number = ((self.low & TYPE_MASK) >> TYPE_SHIFT) as u8 - 1;
        OutputType::from_bytes(&[number]).expect("a coin's output type")
    }

    fn compact_value(self) -> u32 {
        (self.high >> 32) as u32
    }
}

#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Bucket([Slot; WAYS]);

const _: () = assert!(size_of::<Bucket>() == 64);

/// The shard a key belongs to, and its bits there.
#[inline]
fn route(key: UtxoKey) -> (usize, u64, u16) {
    let (prefix, vout) = key.split();
    let mixed = prefix ^ spread(vout);
    ((mixed >> KEY_BITS) as usize, mixed & ((1 << KEY_BITS) - 1), vout)
}

#[inline]
fn spread(vout: u16) -> u64 {
    u64::from(vout).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[inline]
pub fn shard_of(key: UtxoKey) -> usize {
    route(key).0
}

/// Asks for the cache line at `bucket`, without waiting for it.
#[inline(always)]
fn prefetch(bucket: &Bucket) {
    let at = std::ptr::from_ref(bucket);
    // SAFETY: a hint about memory `bucket` borrows: it changes no register or value.
    #[cfg(target_arch = "aarch64")]
    unsafe {
        std::arch::asm!("prfm pldl1keep, [{at}]", at = in(reg) at, options(nostack, preserves_flags, readonly));
    }
    // SAFETY: as above.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>(at.cast());
    }
}

/// The other bucket of the slot tagged `tag` that sits in `bucket`.
#[inline]
fn other(stripes: u64, bucket: usize, tag: u64) -> usize {
    let rest = tag & REST_MASK;
    let vout = (tag >> VOUT_SHIFT) & 0xFFFF;
    let mix = rest.wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (rest >> 19)
        ^ vout.wrapping_mul(0x94D0_49BB_1331_11EB);
    let step = (mix >> STRIPE_BITS) % stripes;
    let step = if tag & SECOND == 0 { step } else { stripes - step };
    let stripe = ((bucket as u64 >> STRIPE_BITS) + step) % stripes;
    let low = (bucket as u64 & STRIPE_MASK) ^ (mix & STRIPE_MASK | 1);
    ((stripe << STRIPE_BITS) | low) as usize
}

struct Table {
    buckets: Vec<Bucket>,
    stripes: u64,
    live: usize,
    /// Picks which slot of a full bucket moves out.
    turn: u64,
}

impl Table {
    fn new(stripes: u64) -> Self {
        Self {
            buckets: zeroed(stripes as usize * (1 << STRIPE_BITS)),
            stripes,
            live: 0,
            turn: 0x243F_6A88_85A3_08D3,
        }
    }

    fn is_full_with(&self, more: usize) -> bool {
        (self.live + more) * 100 > self.buckets.len() * WAYS * FULL_PERCENT
    }

    /// A key's first bucket, and its slot's tag there.
    #[inline]
    fn first(&self, key: u64, vout: u16) -> (usize, u64) {
        let stripe = key >> STRIPE_BITS;
        let bucket = ((stripe % self.stripes) << STRIPE_BITS) | (key & STRIPE_MASK);
        let tag = (stripe / self.stripes) | (u64::from(vout) << VOUT_SHIFT);
        (bucket as usize, tag)
    }

    /// The key of the slot that sits in `bucket`.
    fn key(&self, bucket: usize, slot: Slot) -> (u64, u16) {
        let first = if slot.low & SECOND == 0 { bucket } else { other(self.stripes, bucket, slot.low) } as u64;
        let stripe = (slot.low & REST_MASK) * self.stripes + (first >> STRIPE_BITS);
        ((stripe << STRIPE_BITS) | (first & STRIPE_MASK), slot.vout())
    }

    fn take(&mut self, key: u64, vout: u16) -> Option<Slot> {
        let (first, tag) = self.first(key, vout);
        for (bucket, tag) in [(first, tag), (other(self.stripes, first, tag), tag | SECOND)] {
            for slot in &mut self.buckets[bucket].0 {
                if slot.low & TAG_MASK == tag && slot.is_occupied() {
                    self.live -= 1;
                    return Some(std::mem::replace(slot, Slot::EMPTY));
                }
            }
        }
        None
    }

    /// A coin whose key isn't there on its way to its first bucket, `coin` being its slot without
    /// the key.
    fn arriving(&self, key: u64, vout: u16, coin: Slot) -> (usize, Slot) {
        let (first, tag) = self.first(key, vout);
        prefetch(&self.buckets[first]);
        (first, Slot { low: coin.low & !TAG_MASK | tag, high: coin.high })
    }

    /// Lets every slot of `moving` into the bucket it comes with. One that finds it full takes a
    /// slot's place, and that slot moves on to its own other bucket. All take a step in turn, so
    /// the next buckets come from memory together. Those still moving at the end are left there.
    fn settle(&mut self, moving: &mut Vec<(usize, Slot)>) {
        self.live += moving.len();
        for _ in 0..MAX_ROUNDS {
            moving.retain_mut(|(bucket, slot)| {
                let slots = &mut self.buckets[*bucket].0;
                if let Some(free) = slots.iter_mut().find(|slot| !slot.is_occupied()) {
                    *free = *slot;
                    return false;
                }
                self.turn = self.turn.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                std::mem::swap(&mut slots[(self.turn >> 62) as usize], slot);
                *bucket = other(self.stripes, *bucket, slot.low);
                slot.low ^= SECOND;
                prefetch(&self.buckets[*bucket]);
                true
            });
            if moving.is_empty() {
                return;
            }
        }
        self.live -= moving.len();
    }
}

/// `len` empty buckets, straight from zeroed pages: they take memory as they are first written.
fn zeroed(len: usize) -> Vec<Bucket> {
    let layout = std::alloc::Layout::array::<Bucket>(len).expect("a table's size");
    // SAFETY: `len` is never 0; an all-zero bucket is four empty slots; the vector owns exactly
    // the allocation, made with the layout it frees it with.
    unsafe {
        let at = std::alloc::alloc_zeroed(layout);
        if at.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Vec::from_raw_parts(at.cast(), len, len)
    }
}

pub struct Shard {
    table: Table,
    /// The values a slot can't hold.
    large: FxHashMap<UtxoKey, Sats>,
    /// The coins that pay a script instead of an address.
    scripts: FxHashMap<UtxoKey, Script>,
}

impl Shard {
    /// Takes the coins of `spent`, in order: `None` for one that isn't there.
    pub fn take_all(&mut self, spent: &[UtxoKey]) -> Vec<Option<Coin>> {
        let mut coins = Vec::with_capacity(spent.len());
        for keys in spent.chunks(AHEAD) {
            for &key in keys {
                let (_, key, vout) = route(key);
                let (first, tag) = self.table.first(key, vout);
                prefetch(&self.table.buckets[first]);
                prefetch(&self.table.buckets[other(self.table.stripes, first, tag)]);
            }
            coins.extend(keys.iter().map(|&key| self.take(key)));
        }
        coins
    }

    fn take(&mut self, key: UtxoKey) -> Option<Coin> {
        let (_, bits, vout) = route(key);
        let slot = self.table.take(bits, vout)?;
        let output_type = slot.output_type();
        Some(Coin {
            txout_index: slot.txout_index(),
            value: match slot.compact_value() {
                LARGE => self.large.remove(&key).expect("a large coin's value"),
                value => Sats::from_compact(value),
            },
            output_type,
            script: if output_type.is_addr() {
                Script::of_address(output_type)
            } else {
                self.scripts.remove(&key).expect("a script coin's facts")
            },
        })
    }

    /// Puts in `made`: outputs whose keys aren't there.
    pub fn insert_all(&mut self, mut made: impl ExactSizeIterator<Item = (UtxoKey, Coin)>) {
        let mut moving = Vec::with_capacity(AHEAD);
        while made.len() > 0 {
            for (key, coin) in made.by_ref().take(AHEAD) {
                let (_, bits, vout) = route(key);
                let slot = self.slot(key, coin);
                moving.push(self.table.arriving(bits, vout, slot));
            }
            self.settle(&mut moving);
        }
    }

    /// `coin`'s slot without its key; what the slot can't hold goes beside the table.
    fn slot(&mut self, key: UtxoKey, coin: Coin) -> Slot {
        let txout_index = u64::from(coin.txout_index);
        assert!(txout_index < MAX_TXOUT, "output number past 2^36");
        let value = coin.value.to_compact().unwrap_or_else(|| {
            self.large.insert(key, coin.value);
            LARGE
        });
        if !coin.output_type.is_addr() {
            self.scripts.insert(key, coin.script);
        }
        Slot {
            low: ((coin.output_type as u64 + 1) << TYPE_SHIFT) | ((txout_index >> 32) << TXOUT_SHIFT),
            high: (txout_index & 0xFFFF_FFFF) | (u64::from(value) << 32),
        }
    }

    /// Settles `moving`, in a larger table if this one is too full for it.
    fn settle(&mut self, moving: &mut Vec<(usize, Slot)>) {
        self.table.settle(moving);
        while !moving.is_empty() {
            let homeless: Vec<_> =
                moving.drain(..).map(|(bucket, slot)| (self.table.key(bucket, slot), slot)).collect();
            self.grow();
            moving.extend(homeless.into_iter().map(|((key, vout), slot)| self.table.arriving(key, vout, slot)));
            self.table.settle(moving);
        }
    }

    /// Moves the coins to a table a quarter larger. Both are held meanwhile.
    fn grow(&mut self) {
        let stripes = self.table.stripes + self.table.stripes / 4;
        let old = std::mem::replace(&mut self.table, Table::new(stripes));
        let mut moving = Vec::with_capacity(AHEAD + WAYS);
        for (bucket, slots) in old.buckets.iter().enumerate() {
            for &slot in slots.0.iter().filter(|slot| slot.is_occupied()) {
                let (key, vout) = old.key(bucket, slot);
                moving.push(self.table.arriving(key, vout, slot));
            }
            if moving.len() >= AHEAD {
                self.settle(&mut moving);
            }
        }
        self.settle(&mut moving);
    }
}

pub struct Coins(pub [Shard; SHARDS]);

impl Coins {
    pub fn new() -> Self {
        Self(std::array::from_fn(|_| Shard {
            table: Table::new(FIRST_STRIPES),
            large: FxHashMap::default(),
            scripts: FxHashMap::default(),
        }))
    }

    /// Grows each shard that `more` coins of its own would fill, one after the other: only one
    /// old table is held at a time.
    pub fn make_room(&mut self, more: [usize; SHARDS]) {
        for (shard, more) in self.0.iter_mut().zip(more) {
            while shard.table.is_full_with(more) {
                shard.grow();
            }
        }
    }

    pub fn len(&self) -> usize {
        self.0.iter().map(|shard| shard.table.live).sum()
    }

    /// The bytes of the tables alone.
    pub fn table_bytes(&self) -> usize {
        self.0.iter().map(|shard| size_of_val(&shard.table.buckets[..])).sum()
    }
}
