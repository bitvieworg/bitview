//! BIP352 from the receiver's side: the public key each input contributes, then the tweak of the
//! transaction, `input_hash·A`, which a wallet multiplies by its scan key. Keys are found as bytes
//! and parsed through a scan-owned direct-mapped [`PointsCache`]: parsing takes a square root, and
//! transactions spend the same keys over and over within and across blocks.

use std::sync::{Mutex, MutexGuard};

use bitcoin::{
    hashes::{Hash, hash160},
    secp256k1::XOnlyPublicKey,
};
use bitview_secp256k1_sys::{GlvCombCache, PublicKey, combine_batch, tweak_mul_batch};
use bitview_primitives::Tweak;
use rayon::{current_num_threads, current_thread_index};
use sha2::{Digest, Sha256};

/// What an input spends, as far as BIP352 tells input keys apart; every other output type
/// contributes no key.
#[derive(Clone, Copy)]
pub enum Prevout {
    /// The public key hash the spent output locks to.
    P2PKH([u8; 20]),
    P2SH,
    P2WPKH,
    /// The spent output's x-only key.
    P2TR([u8; 32]),
}

/// BIP341's NUMS point H: a script path spend from this internal key has no key path, so BIP352
/// counts no key for it.
const NUMS_H: [u8; 32] = [
    0x50, 0x92, 0x9b, 0x74, 0xc1, 0xa0, 0x49, 0x54, 0xb7, 0x8b, 0x4b, 0x60, 0x35, 0xe9, 0x7a, 0x5e,
    0x07, 0x8a, 0x5a, 0x0f, 0x28, 0xec, 0x96, 0xd5, 0x47, 0xbf, 0xee, 0x9a, 0xce, 0x80, 0x3a, 0xc0,
];

/// BIP341: the last of at least two witness items is the annex when it starts with this byte.
const ANNEX_TAG: u8 = 0x50;

/// The scriptSig of a P2SH-P2WPKH spend starts with a single 22-byte push of the redeem script,
/// which is `OP_0` and a 20-byte push.
const P2SH_P2WPKH_SCRIPT_SIG: [u8; 3] = [0x16, 0x00, 0x14];

/// A compressed public key's bytes, parsed through [`PointsCache`].
pub type Key = [u8; 33];

/// The tail of a witness stack: only the item count and last two items are needed by BIP352.
#[derive(Clone, Copy, Default)]
pub(crate) struct WitnessTail<'a> {
    pub len: usize,
    pub prev: &'a [u8],
    pub last: &'a [u8],
}

/// Whether a Taproot spend's witness contributes an input key under BIP352 (key-path or
/// non-NUMS-H script-path; empty witness and NUMS-H script-path contribute none).
pub(crate) fn p2tr_witness_has_key(witness: WitnessTail<'_>) -> bool {
    if witness.len == 0 {
        return false;
    }
    let (items, control_block) = if witness.len > 1 && witness.last.first() == Some(&ANNEX_TAG) {
        (witness.len - 1, witness.prev)
    } else {
        (witness.len, witness.last)
    };
    // A script path spend: its control block is the last item left, the internal key
    // after its first byte.
    !(items > 1 && control_block.get(1..33) == Some(&NUMS_H[..]))
}

/// The input's public key, if BIP352 counts one: compressed keys only, a P2TR output key lifted to
/// its even point. Bytes that aren't a point count nothing once parsed.
pub(crate) fn input_key(
    prevout: &Prevout,
    script_sig: &[u8],
    witness: WitnessTail<'_>,
) -> Option<Key> {
    match prevout {
        Prevout::P2PKH(hash) => p2pkh_key(script_sig, hash),
        Prevout::P2SH => {
            if script_sig.len() != 23 || script_sig[..3] != P2SH_P2WPKH_SCRIPT_SIG {
                return None;
            }
            if witness.len == 0 {
                return None;
            }
            compressed_key(witness.last)
        }
        Prevout::P2WPKH => {
            if witness.len == 0 {
                return None;
            }
            compressed_key(witness.last)
        }
        Prevout::P2TR(output_key) => p2tr_witness_has_key(witness).then(|| even(output_key)),
    }
}

/// Fast path for a confirmed standard 2-push P2PKH spend: `[sig_len 1..=73][sig][0x21][33B pk]`.
/// Bitcoin consensus verifies `HASH160(pk) == spent_p2pkh_hash` for any confirmed spend of this
/// exact shape. Any non-standard or malleated `script_sig` returns `None` so the caller falls back
/// to reading the spent output's 20-byte hash and running [`p2pkh_key`].
pub(crate) fn std2_p2pkh_key(script_sig: &[u8]) -> Option<Key> {
    let sig_len = *script_sig.first()? as usize;
    if (1..=73).contains(&sig_len)
        && script_sig.len() == 1 + sig_len + 1 + 33
        && script_sig[1 + sig_len] == 0x21
    {
        let pk = &script_sig[2 + sig_len..];
        if matches!(pk[0], 0x02 | 0x03) {
            return pk.try_into().ok();
        }
    }
    None
}

/// The key of a P2PKH spend, malleated scriptSigs included: the last 33-byte window of the
/// scriptSig that hashes to the spent output's key hash (another window matches only with the same
/// bytes, the same key, or by a hash160 collision, so the first match is the key, valid or not).
fn p2pkh_key(script_sig: &[u8], hash: &[u8; 20]) -> Option<Key> {
    script_sig.windows(33).rev().find_map(|window| {
        (hash160::Hash::hash(window).as_byte_array() == hash)
            .then(|| compressed_key(window))
            .flatten()
    })
}

fn compressed_key(bytes: &[u8]) -> Option<Key> {
    bytes.try_into().ok()
}

/// An x-only key lifted to its even point, `0x02 ‖ x`: on the curve exactly when it parses.
pub fn even(x: &[u8]) -> Key {
    let mut key = [0x02; 33];
    key[1..].copy_from_slice(x);
    key
}

const MIN_CACHE_SLOTS: usize = 1_024;
const MAX_CACHE_SLOTS: usize = 65_536;

#[derive(Clone, Copy)]
enum CacheSlot {
    Empty,
    Invalid(Key),
    Valid(Key, PublicKey),
}

/// Reusable per-worker scratch buffers for [`Tweaker::tweak_batch`].
#[derive(Default)]
struct BatchScratch {
    pubkeys: Vec<PublicKey>,
    offsets: Vec<usize>,
    sums: Vec<PublicKey>,
    sum_ok: Vec<u8>,
    mul_pks: Vec<PublicKey>,
    mul_tweaks: Vec<[u8; 32]>,
    mul_cand_idx: Vec<usize>,
    out_ser33: Vec<[u8; 33]>,
    out_ok: Vec<u8>,
}

/// Direct-mapped cache of compressed public keys parsed through `libsecp256k1`, plus the worker's
/// 5-bit GLV comb cache and batch scratch buffers.
pub struct PointsCache {
    slots: Vec<CacheSlot>,
    comb: Option<GlvCombCache>,
    scratch: BatchScratch,
}

impl PointsCache {
    fn empty() -> Self {
        Self {
            slots: Vec::new(),
            comb: None,
            scratch: BatchScratch::default(),
        }
    }

    fn ensure_init(&mut self, capacity: usize) {
        if self.slots.is_empty() {
            debug_assert!(capacity.is_power_of_two());
            self.slots = vec![CacheSlot::Empty; capacity];
        }
    }

    /// The point of `key`, parsed on a cache miss and cached for reuse.
    pub(crate) fn get_or_parse(&mut self, key: &Key) -> Option<PublicKey> {
        let mask = self.slots.len() - 1;
        let slot = &mut self.slots[slot_of(key) & mask];
        match slot {
            CacheSlot::Valid(cached, pk) if *cached == *key => return Some(*pk),
            CacheSlot::Invalid(cached) if *cached == *key => return None,
            _ => {}
        }
        let parsed = PublicKey::from_slice(key);
        *slot = match parsed {
            Some(pk) => CacheSlot::Valid(*key, pk),
            None => CacheSlot::Invalid(*key),
        };
        parsed
    }

    pub(crate) fn begin_batch(&mut self) {
        self.scratch.pubkeys.clear();
        self.scratch.offsets.clear();
        self.scratch.offsets.push(0);
    }

    pub(crate) fn push_batch_key(&mut self, pk: PublicKey) {
        self.scratch.pubkeys.push(pk);
    }

    pub(crate) fn end_batch_candidate(&mut self) {
        self.scratch.offsets.push(self.scratch.pubkeys.len());
    }
}

fn slot_of(key: &Key) -> usize {
    let hi = u64::from_le_bytes(key[1..9].try_into().unwrap());
    let lo = u64::from_le_bytes(key[25..33].try_into().unwrap());
    (lo ^ hi.rotate_left(17) ^ u64::from(key[0])) as usize
}

/// Per-worker [`PointsCache`] slots owned by one compute run and dropped when it returns.
///
/// Indexed by `rayon::current_thread_index()` so each worker locks its own slot uncontended and
/// allocates its backing table lazily on first use, avoiding leaking cache memory into
/// process-lifetime global thread-local storage.
pub struct PointsCaches {
    slots: Vec<Mutex<PointsCache>>,
    capacity: usize,
}

impl PointsCaches {
    pub(crate) fn new(key_hint: usize) -> Self {
        let workers = current_num_threads().max(1);
        let capacity = key_hint
            .checked_next_power_of_two()
            .unwrap_or(MAX_CACHE_SLOTS)
            .clamp(MIN_CACHE_SLOTS, MAX_CACHE_SLOTS);
        Self {
            slots: (0..workers)
                .map(|_| Mutex::new(PointsCache::empty()))
                .collect(),
            capacity,
        }
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, PointsCache> {
        let idx = current_thread_index().unwrap_or(0) % self.slots.len();
        let mut guard = self.slots[idx].lock().unwrap();
        guard.ensure_init(self.capacity);
        guard
    }
}

/// Whether a Taproot output's x-only key is a point on the curve. One that isn't can't be spent or
/// be a silent payment, and spdk refuses a whole block's outputs over it.
pub fn is_on_curve(key: &[u8]) -> bool {
    XOnlyPublicKey::from_slice(key).is_ok()
}

/// Computes tweaks, from any thread.
pub struct Tweaker {
    /// `BIP0352/Inputs`' tagged hash, its tag already hashed in.
    inputs_hash: Sha256,
}

impl Default for Tweaker {
    fn default() -> Self {
        let tag = Sha256::digest(b"BIP0352/Inputs");
        let mut inputs_hash = Sha256::new();
        inputs_hash.update(tag);
        inputs_hash.update(tag);
        Self { inputs_hash }
    }
}

impl Tweaker {
    /// Combines each candidate's input keys with shared inversions, hashes `(smallest_outpoint, A)`
    /// for `BIP0352/Inputs`, and multiplies `input_hash · A` with shared inversions (and the
    /// worker's 5-bit GLV comb cache when `use_comb` is true).
    ///
    /// Expects `cache` to have been populated via `begin_batch` / `push_batch_key` /
    /// `end_batch_candidate` for `count` candidates. Calls `on_tweak(candidate_index, tweak)` in
    /// candidate order for each eligible transaction.
    pub(crate) fn tweak_batch(
        &self,
        cache: &mut PointsCache,
        count: usize,
        smallest_outpoint: impl Fn(usize) -> [u8; 36],
        use_comb: bool,
        mut on_tweak: impl FnMut(usize, Tweak),
    ) {
        if count == 0 {
            return;
        }
        let comb = if use_comb {
            if cache.comb.is_none() {
                cache.comb = GlvCombCache::new();
            }
            cache.comb.as_mut()
        } else {
            None
        };
        let scratch = &mut cache.scratch;
        debug_assert_eq!(scratch.offsets.len(), count + 1);

        let has_multi = (0..count).any(|i| scratch.offsets[i + 1] - scratch.offsets[i] >= 2);
        if has_multi {
            combine_batch(
                &scratch.pubkeys,
                &scratch.offsets,
                &mut scratch.sums,
                &mut scratch.sum_ok,
            );
        }

        scratch.mul_pks.clear();
        scratch.mul_tweaks.clear();
        scratch.mul_cand_idx.clear();
        for i in 0..count {
            let sum = if has_multi {
                if scratch.sum_ok[i] == 0 {
                    continue;
                }
                scratch.sums[i]
            } else {
                let start = scratch.offsets[i];
                let end = scratch.offsets[i + 1];
                if start == end {
                    continue;
                }
                debug_assert_eq!(end - start, 1);
                scratch.pubkeys[start]
            };
            let mut hash = self.inputs_hash.clone();
            hash.update(smallest_outpoint(i));
            hash.update(sum.serialize());
            scratch.mul_pks.push(sum);
            scratch.mul_tweaks.push(hash.finalize().into());
            scratch.mul_cand_idx.push(i);
        }

        if scratch.mul_pks.is_empty() {
            return;
        }

        tweak_mul_batch(
            &scratch.mul_pks,
            &scratch.mul_tweaks,
            &mut scratch.out_ser33,
            &mut scratch.out_ok,
            comb,
        );

        for (k, &ok) in scratch.out_ok.iter().enumerate() {
            if ok != 0 {
                on_tweak(scratch.mul_cand_idx[k], Tweak::from(scratch.out_ser33[k]));
            }
        }
    }
}
