//! Every unspent output, in memory, while the first sync reads the chain: what an input needs to
//! know about the output it spends, at 16 bytes an output.
//!
//! A two-choice cuckoo table of 128-byte buckets, one cache line of an Apple core, in [`SHARDS`]
//! parts that threads fill side by side. A bucket's number holds part of its keys, so a slot stores
//! only the rest, and any table of [`FIRST_STRIPES`] stripes or more keeps every key whole.

use std::{
    array,
    fs::{self, File},
    io::{self, BufReader, BufWriter, ErrorKind, Read, Write},
    path::Path,
    slice,
};

use bitcoin::constants::WITNESS_SCALE_FACTOR;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Lengths, OutputType, Sats, SigOps32, StoreValue, TxOutIndex, TypeIndex};
use bitview_store::set_nocache;
use rustc_hash::FxHashMap;
use vecdb::{Bytes, OverflowVecValue};

use super::{
    checkpoint::{FILE_LEN, decode, encode},
    deferred_h2i::{PARTITIONS, SpoolLens},
    utxo::{LARGE, UtxoKey},
};
use crate::processor::txout::is_single_sig;

/// Several times the cores, whose speeds differ: a slow one then holds up the rest by one small
/// shard at most.
const SHARD_BITS: u32 = 6;
pub const SHARDS: usize = 1 << SHARD_BITS;
/// The bits of a key left once its shard is known, beside its 16-bit vout.
const KEY_BITS: u32 = 64 - SHARD_BITS;
/// 8 fill a cache line, and at 89% full an insert then visits about 2 buckets where 4 made it 3.
const WAYS: usize = 8;
/// A shard is so many stripes of 2^14 buckets: 2 MB each, any number of them.
const STRIPE_BITS: u32 = 14;
const STRIPE_MASK: u64 = (1 << STRIPE_BITS) - 1;
/// 3.36 GB for all the shards: room for 195 million coins, past the most the chain has had (186
/// million), so a first sync never stops to grow them. Under 16, a key's rest passes its 40 bits.
const FIRST_STRIPES: u64 = 25;
/// A shard grows once this full. The table's own limit is past 99%.
const FULL_PERCENT: usize = 93;
/// Rounds without a coin finding its place before a table counts as too full. Under
/// [`FULL_PERCENT`] a few dozen do it.
const MAX_ROUNDS: usize = 512;
/// How many lookups have their buckets on the way from memory at once.
const AHEAD: usize = 16;

const REST_BITS: u32 = 40;
const REST_MASK: u64 = (1 << REST_BITS) - 1;
const _: () = assert!(FIRST_STRIPES << REST_BITS >= 1 << (KEY_BITS - STRIPE_BITS));
/// Set when the slot sits in its key's second bucket.
const SECOND: u64 = 1 << REST_BITS;
const VOUT_SHIFT: u32 = 41;
/// The output's type plus one, so an occupied slot is never 0 here.
const TYPE_SHIFT: u32 = 57;
const TYPE_MASK: u64 = 0xF << TYPE_SHIFT;
/// The output number's bits past 32, its low ones being in `high`.
const TXOUT_SHIFT: u32 = 61;
const MAX_TXOUT: u64 = 1 << 35;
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

    /// The slot's coin; `large` and `script` tell what it can't hold.
    fn coin(self, large: impl FnOnce() -> Sats, script: impl FnOnce() -> Script) -> Coin {
        let output_type = self.output_type();
        Coin {
            txout_index: self.txout_index(),
            value: match self.compact_value() {
                LARGE => large(),
                value => Sats::from_compact(value),
            },
            output_type,
            script: if output_type.is_addr() { Script::of_address(output_type) } else { script() },
        }
    }
}

#[derive(Clone, Copy)]
#[repr(C, align(128))]
struct Bucket([Slot; WAYS]);

const _: () = assert!(size_of::<Bucket>() == 128);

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

/// Asks for `bucket`, without waiting for it.
#[inline(always)]
fn prefetch(bucket: &Bucket) {
    let at = std::ptr::from_ref(bucket);
    // SAFETY: a hint about memory `bucket` borrows: it changes no register or value.
    #[cfg(target_arch = "aarch64")]
    unsafe {
        std::arch::asm!("prfm pldl1keep, [{at}]", at = in(reg) at, options(nostack, preserves_flags, readonly));
    }
    // SAFETY: as above. Its lines are 64 bytes, so a bucket is two of them.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
        _mm_prefetch::<_MM_HINT_T0>(at.cast());
        _mm_prefetch::<_MM_HINT_T0>(at.cast::<i8>().add(64));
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

    /// Puts in `coins`, keys that aren't there, each slot without its key. A coin that finds its
    /// bucket full takes a slot's place, and that slot moves on to its own other bucket.
    /// [`AHEAD`] of them are under way at once, so no move waits for memory alone. When none of
    /// those finds a place any more, they come back.
    fn fill(&mut self, coins: &mut impl Iterator<Item = (u64, u16, Slot)>) -> Vec<(u64, u16, Slot)> {
        let mut moving = Vec::with_capacity(AHEAD);
        let mut rounds = 0;
        while rounds < MAX_ROUNDS {
            for (key, vout, coin) in coins.by_ref().take(AHEAD - moving.len()) {
                let (first, tag) = self.first(key, vout);
                prefetch(&self.buckets[first]);
                moving.push((first, Slot { low: coin.low & !TAG_MASK | tag, high: coin.high }));
            }
            if moving.is_empty() {
                break;
            }
            let before = moving.len();
            moving.retain_mut(|(bucket, slot)| !self.place(bucket, slot));
            self.live += before - moving.len();
            rounds = if moving.len() < before { 0 } else { rounds + 1 };
        }
        let homeless = moving.into_iter();
        homeless
            .map(|(bucket, slot)| {
                let (key, vout) = self.key(bucket, slot);
                (key, vout, slot)
            })
            .collect()
    }

    /// Puts `slot` in `bucket`, or swaps it for one there that has to go on: `slot` and `bucket`
    /// are then that one and where it goes.
    fn place(&mut self, bucket: &mut usize, slot: &mut Slot) -> bool {
        let slots = &mut self.buckets[*bucket].0;
        if let Some(free) = slots.iter_mut().find(|slot| !slot.is_occupied()) {
            *free = *slot;
            return true;
        }
        self.turn = self.turn.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        std::mem::swap(&mut slots[(self.turn >> 61) as usize], slot);
        *bucket = other(self.stripes, *bucket, slot.low);
        slot.low ^= SECOND;
        prefetch(&self.buckets[*bucket]);
        false
    }

    /// The occupied slots, each with its bucket.
    fn slots(&self) -> impl Iterator<Item = (usize, Slot)> {
        self.buckets.iter().enumerate().flat_map(|(bucket, slots)| {
            slots.0.into_iter().filter(|slot| slot.is_occupied()).map(move |slot| (bucket, slot))
        })
    }

    /// The table a quarter larger, `homeless` coins included. Both are held meanwhile.
    fn grown(&self, homeless: &[(u64, u16, Slot)]) -> Self {
        let mut stripes = self.stripes;
        loop {
            stripes += stripes / 4;
            let mut grown = Self::new(stripes);
            let coins = self.slots().map(|(bucket, slot)| {
                let (key, vout) = self.key(bucket, slot);
                (key, vout, slot)
            });
            if grown.fill(&mut homeless.iter().copied().chain(coins)).is_empty() {
                return grown;
            }
        }
    }
}

/// `len` empty buckets, straight from zeroed pages: they take memory as they are first written.
fn zeroed(len: usize) -> Vec<Bucket> {
    let layout = std::alloc::Layout::array::<Bucket>(len).expect("a table's size");
    // SAFETY: `len` is never 0; an all-zero bucket is eight empty slots; the vector owns exactly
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
        Some(slot.coin(
            || self.large.remove(&key).expect("a large coin's value"),
            || self.scripts.remove(&key).expect("a script coin's facts"),
        ))
    }

    /// The shard's coins; `s` is its number.
    pub fn coins(&self, s: usize) -> impl Iterator<Item = (UtxoKey, Coin)> {
        self.table.slots().map(move |(bucket, slot)| {
            let (bits, vout) = self.table.key(bucket, slot);
            let mixed = ((s as u64) << KEY_BITS) | bits;
            let key = UtxoKey::from_parts(mixed ^ spread(vout), vout);
            (key, slot.coin(|| self.large[&key], || self.scripts[&key]))
        })
    }

    /// Puts in `made`: outputs whose keys aren't there.
    pub fn insert_all(&mut self, made: impl Iterator<Item = (UtxoKey, Coin)>) {
        let Self { table, large, scripts } = self;
        let mut coins = made
            .map(|(key, coin)| {
                let (_, bits, vout) = route(key);
                let txout_index = u64::from(coin.txout_index);
                assert!(txout_index < MAX_TXOUT, "output number past 2^35");
                let value = coin.value.to_compact().unwrap_or_else(|| {
                    large.insert(key, coin.value);
                    LARGE
                });
                if !coin.output_type.is_addr() {
                    scripts.insert(key, coin.script);
                }
                let slot = Slot {
                    low: ((coin.output_type as u64 + 1) << TYPE_SHIFT) | ((txout_index >> 32) << TXOUT_SHIFT),
                    high: (txout_index & 0xFFFF_FFFF) | (u64::from(value) << 32),
                };
                (bits, vout, slot)
            })
            .fuse();
        loop {
            let homeless = table.fill(&mut coins);
            if homeless.is_empty() {
                return;
            }
            *table = table.grown(&homeless);
        }
    }
}

pub struct Coins(pub [Shard; SHARDS]);

/// The first sync's save, one file and so one step: what the coins are the unspent outputs of, the
/// lengths of the address spools and of what follows, then every shard's buckets, then what their
/// slots can't hold.
const FILE: &str = "coins.bin";
/// Raise it when a slot's bits, a key's way to its bucket or this file change: a save of another
/// layout is no save, and the first sync starts again.
const LAYOUT: u64 = 1;
/// One page, so that the buckets after it are written in whole pages.
const HEADER: usize = 4096;
const LENGTHS_AT: usize = size_of::<u64>();
const SPOOLS_AT: usize = LENGTHS_AT + FILE_LEN;
const COUNTS_AT: usize = SPOOLS_AT + PARTITIONS * size_of::<u64>();
/// A shard's stripes, coins, large values and scripts.
const COUNTS: usize = 4;
const _: () = assert!(COUNTS_AT + SHARDS * COUNTS * size_of::<u64>() <= HEADER);

impl Coins {
    pub fn new() -> Self {
        Self(array::from_fn(|_| Shard {
            table: Table::new(FIRST_STRIPES),
            large: FxHashMap::default(),
            scripts: FxHashMap::default(),
        }))
    }

    /// Writes the coins to `dir`, in place of those saved before: the unspent outputs of the
    /// blocks `lengths` covers, whose addresses fill `spools`.
    pub fn save(&self, dir: &Path, lengths: &Lengths, spools: &SpoolLens) -> Result<()> {
        debug_assert!(Exit::is_locked(), "coins saved outside the exit lock");
        let path = dir.join(FILE);
        let pending = path.with_extension("pending");
        let mut header = LAYOUT.to_le_bytes().to_vec();
        header.extend(encode(lengths));
        header.extend(spools.iter().flat_map(|len| len.to_le_bytes()));
        for Shard { table, large, scripts } in &self.0 {
            let counts: [u64; COUNTS] =
                [table.stripes, table.live as u64, large.len() as u64, scripts.len() as u64];
            header.extend(counts.into_iter().flat_map(u64::to_le_bytes));
        }
        header.resize(HEADER, 0);
        let mut file = File::create(&pending)?;
        set_nocache(&file);
        file.write_all(&header)?;
        for shard in &self.0 {
            file.write_all(bytes(&shard.table.buckets))?;
        }
        let mut file = BufWriter::new(file);
        for shard in &self.0 {
            for (key, &value) in &shard.large {
                file.write_all(&key.to_store_bytes())?;
                file.write_all(&u64::from(value).to_le_bytes())?;
            }
            for (key, script) in &shard.scripts {
                file.write_all(&key.to_store_bytes())?;
                file.write_all(&u32::from(script.type_index).to_le_bytes())?;
                file.write_all(&u32::from(script.legacy_sigop_cost).to_le_bytes())?;
                file.write_all(&[u8::from(script.is_post_quantum)])?;
            }
        }
        file.flush()?;
        drop(file);
        fs::rename(&pending, &path)?;
        Ok(())
    }

    /// The blocks whose coins `dir` holds and the address spools' lengths then, `None` without a
    /// save this build can read.
    pub fn saved(dir: &Path) -> Result<Option<(Lengths, SpoolLens)>> {
        let mut file = match File::open(dir.join(FILE)) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let header = read::<HEADER>(&mut file)?;
        if number(&header, 0) != LAYOUT {
            return Ok(None);
        }
        let lengths = decode(&header[LENGTHS_AT..SPOOLS_AT]).expect("its length");
        Ok(Some((lengths, array::from_fn(|p| number(&header[SPOOLS_AT..], p)))))
    }

    /// The coins `dir` holds.
    pub fn load(dir: &Path) -> Result<Self> {
        let mut file = File::open(dir.join(FILE))?;
        set_nocache(&file);
        let header = read::<HEADER>(&mut file)?;
        let count = |s: usize, at: usize| number(&header[COUNTS_AT..], s * COUNTS + at);
        let mut coins = Self(array::from_fn(|s| Shard {
            table: Table { live: count(s, 1) as usize, ..Table::new(count(s, 0)) },
            large: FxHashMap::default(),
            scripts: FxHashMap::default(),
        }));
        for shard in &mut coins.0 {
            file.read_exact(bytes_mut(&mut shard.table.buckets))?;
        }
        let mut file = BufReader::new(file);
        for (s, shard) in coins.0.iter_mut().enumerate() {
            for _ in 0..count(s, 2) {
                let key = UtxoKey::from_store_bytes(read(&mut file)?);
                shard.large.insert(key, Sats::from(u64::from_le_bytes(read(&mut file)?)));
            }
            for _ in 0..count(s, 3) {
                let key = UtxoKey::from_store_bytes(read(&mut file)?);
                let script = Script {
                    type_index: TypeIndex::from(u32::from_le_bytes(read(&mut file)?)),
                    legacy_sigop_cost: SigOps32::new(u32::from_le_bytes(read(&mut file)?)),
                    is_post_quantum: read::<1>(&mut file)? != [0],
                };
                shard.scripts.insert(key, script);
            }
        }
        Ok(coins)
    }

    /// Removes the coins `dir` holds.
    pub fn forget(dir: &Path) -> io::Result<()> {
        super::bulk::remove_if_exists(&dir.join(FILE))
    }

    /// Grows each shard that `more` coins of its own would fill, one after the other: only one
    /// old table is held at a time.
    pub fn make_room(&mut self, more: [usize; SHARDS]) {
        for (shard, more) in self.0.iter_mut().zip(more) {
            while shard.table.is_full_with(more) {
                shard.table = shard.table.grown(&[]);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.0.iter().map(|shard| shard.table.live).sum()
    }
}

/// The `at`-th number of `bytes`.
fn number(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes.as_chunks().0[at])
}

fn read<const N: usize>(file: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn bytes(buckets: &[Bucket]) -> &[u8] {
    // SAFETY: a bucket is sixteen `u64`s without padding.
    unsafe { slice::from_raw_parts(buckets.as_ptr().cast(), size_of_val(buckets)) }
}

fn bytes_mut(buckets: &mut [Bucket]) -> &mut [u8] {
    // SAFETY: as above, and any bytes make a bucket.
    unsafe { slice::from_raw_parts_mut(buckets.as_mut_ptr().cast(), size_of_val(buckets)) }
}
