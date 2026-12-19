//! The two block filters BlindBit's light clients test before fetching anything else: BIP158
//! Golomb-coded sets (its basic filters' parameters, keyed by the block hash), one of the block's
//! new Taproot output keys, one of its spends of Taproot outputs.

use bitcoin::bip158::GcsFilterWriter;
use sha2::{Digest, Sha256};

/// BIP158 basic filters' false positive parameter and modulus, which BlindBit's filters use.
const P: u8 = 19;
const M: u64 = 784_931;

/// A Golomb-coded set of `elements` keyed by `block_hash` (internal byte order), as BIP158
/// serializes it: the element count, then the coded deltas. Repeats count once, as in BIP158.
pub fn filter<E: AsRef<[u8]>>(
    block_hash: &[u8; 32],
    elements: impl IntoIterator<Item = E>,
) -> Vec<u8> {
    let [k0, k1] = [0, 8].map(|at| u64::from_le_bytes(block_hash[at..at + 8].try_into().unwrap()));
    let mut bytes = Vec::new();
    let mut writer = GcsFilterWriter::new(&mut bytes, k0, k1, M, P);
    for element in elements {
        writer.add_element(element.as_ref());
    }
    writer.finish().expect("writing to memory");
    bytes
}

/// BlindBit's spent-output hash from the 36-byte raw wire outpoint (`txid || vout_le`).
pub fn spent_hash_raw(outpoint: &[u8; 36], block_hash: &[u8; 32]) -> [u8; 8] {
    let mut hash = Sha256::new();
    hash.update(outpoint);
    hash.update(block_hash);
    *hash
        .finalize()
        .first_chunk::<8>()
        .expect("sha256 is 32 bytes")
}
