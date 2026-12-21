//! Bitcoin's SHA-256 based hashes with SHA-256 through `sha2`, which uses the CPU's SHA
//! instructions when present (about 6x `bitcoin_hashes` on Apple silicon, where the latter has no
//! hardware path).

use bitcoin::hashes::{Hash, ripemd160};
use sha2::{Digest, Sha256, block_api::compress256};

const SHA256_IV: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// SHA-256 of SHA-256.
pub fn sha256d(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(Sha256::digest(bytes)).into()
}

/// First 4 bytes (big-endian `u32`) of `sha256d(version || hash)` for a 21-byte Base58Check
/// payload, running two single-block `compress256` calls directly with fixed FIPS 180-4 padding.
pub(crate) fn sha256d_checksum_21(version: u8, hash: &[u8; 20]) -> u32 {
    let mut block1 = [0u8; 64];
    block1[0] = version;
    block1[1..21].copy_from_slice(hash);
    block1[21] = 0x80;
    // 21 bytes = 168 bits.
    block1[63] = 168;
    let mut state = SHA256_IV;
    compress256(&mut state, &[block1]);

    let mut block2 = [0u8; 64];
    for (dst, word) in block2[..32].as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *dst = word.to_be_bytes();
    }
    block2[32] = 0x80;
    // 32 bytes = 256 bits = 0x0100.
    block2[62] = 1;
    state = SHA256_IV;
    compress256(&mut state, &[block2]);
    state[0]
}

/// RIPEMD-160 of SHA-256 (only RIPEMD-160 runs in software).
pub fn hash160(bytes: &[u8]) -> [u8; 20] {
    ripemd160::Hash::hash(&Sha256::digest(bytes)).to_byte_array()
}

/// Double SHA-256 of raw transaction bytes, stripping the segwit marker, flag, and witness when
/// `segwit_io_end` gives the byte offset where inputs and outputs end.
pub(crate) fn txid_of_raw(raw: &[u8], segwit_io_end: Option<usize>) -> crate::Txid {
    let hash: [u8; 32] = match segwit_io_end {
        Some(io_end) => {
            let mut engine = Sha256::new();
            engine.update(&raw[..4]);
            engine.update(&raw[6..io_end]);
            engine.update(&raw[raw.len() - 4..]);
            Sha256::digest(engine.finalize()).into()
        }
        None => sha256d(raw),
    };
    crate::Txid::from(bitcoin::Txid::from_byte_array(hash))
}
