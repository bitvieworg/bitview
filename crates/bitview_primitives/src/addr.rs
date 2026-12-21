use std::{fmt, str::FromStr};

use bitcoin::{Script, ScriptBuf};
use bitview_error::Error;
use derive_more::{Deref, From};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::OutputType;
use crate::{AddressBytes, Hex, sha256d};

#[cfg(feature = "storage")]
use vecdb::Formattable;

/// Bitcoin address, or the hex public key of a P2PK output.
#[derive(Debug, Clone, PartialEq, Eq, Deref, Serialize, Deserialize, From)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", schemars(
    example = &"04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f",
    example = &"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
    example = &"bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"
))]
pub struct Address(String);

impl Address {
    /// Encodes a standard address script (P2PKH, P2SH, P2WPKH, P2WSH, P2TR, P2A) without
    /// `bitcoin::Address`, returning `None` for P2PK and non-standard scripts.
    pub fn from_standard_script(script: &Script, output_type: OutputType) -> Option<Self> {
        let mut buf = Vec::with_capacity(64);
        write_address(script, output_type, &mut buf)
            .then(|| Self(String::from_utf8(buf).expect("address is ASCII")))
    }
}

impl TryFrom<&ScriptBuf> for Address {
    type Error = Error;
    fn try_from(script: &ScriptBuf) -> Result<Self, Self::Error> {
        Self::try_from((script, OutputType::from(script)))
    }
}

impl TryFrom<(&ScriptBuf, OutputType)> for Address {
    type Error = Error;
    fn try_from((script, output_type): (&ScriptBuf, OutputType)) -> Result<Self, Self::Error> {
        if matches!(output_type, OutputType::P2PK65 | OutputType::P2PK33) {
            // P2PK has no standard address encoding, use raw pubkey hex
            let bytes = AddressBytes::try_from((script, output_type))?;
            return Ok(Self(Hex::from(bytes.as_slice()).into()));
        }
        Self::from_standard_script(script, output_type).ok_or(Error::InvalidAddress)
    }
}

impl TryFrom<&AddressBytes> for Address {
    type Error = Error;
    fn try_from(bytes: &AddressBytes) -> Result<Self, Self::Error> {
        Self::try_from(&bytes.to_script_pubkey())
    }
}

const BASE58: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
/// 58^5, the largest power of 58 below 2^32: one division by it yields five digits.
const BASE58_POW5: u64 = 58 * 58 * 58 * 58 * 58;

/// Base58Check of a version byte and a 20-byte hash, written directly into `out` through stack
/// buffers (zero heap allocation). Divides 32-bit limbs by 58^5 and hashes with the CPU's SHA
/// instructions ([`sha256d`]).
fn write_base58check(version: u8, hash: &[u8], out: &mut Vec<u8>) {
    let mut bytes = [0; 25];
    bytes[0] = version;
    bytes[1..21].copy_from_slice(hash);
    let checksum = sha256d(&bytes[..21]);
    bytes[21..].copy_from_slice(&checksum[..4]);
    // The 25 bytes as seven big-endian 32-bit limbs, the first holding the version byte only.
    let mut limbs = [0u32; 7];
    limbs[0] = u32::from(version);
    for (limb, chunk) in limbs[1..].iter_mut().zip(bytes[1..].as_chunks::<4>().0) {
        *limb = u32::from_be_bytes(*chunk);
    }
    // 2^200 < 58^35: seven divisions give every digit, least significant first.
    let mut digits = [0u8; 35];
    for five in digits.as_chunks_mut::<5>().0 {
        let mut rem = 0;
        for limb in &mut limbs {
            let acc = (rem << 32) | u64::from(*limb);
            *limb = (acc / BASE58_POW5) as u32;
            rem = acc % BASE58_POW5;
        }
        for digit in five {
            *digit = (rem % 58) as u8;
            rem /= 58;
        }
    }
    let zeros = bytes.iter().take_while(|&&byte| byte == 0).count();
    let len = digits
        .iter()
        .rposition(|&digit| digit != 0)
        .map_or(0, |i| i + 1);
    let mut encoded = [0u8; 35];
    encoded[..zeros].fill(b'1');
    for (slot, &digit) in encoded[zeros..zeros + len]
        .iter_mut()
        .zip(digits[..len].iter().rev())
    {
        *slot = BASE58[usize::from(digit)];
    }
    out.extend_from_slice(&encoded[..zeros + len]);
}

const BECH32_CHARSET: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
const BECH32_CONST: u32 = 1;
const BECH32M_CONST: u32 = 0x2bc8_30a3;

const POLYMOD_GEN: [u32; 32] = {
    const GEN: [u32; 5] = [
        0x3b6a_57b2,
        0x2650_8e6d,
        0x1ea1_19fa,
        0x3d42_33dd,
        0x2a14_62b3,
    ];
    let mut table = [0u32; 32];
    let mut top = 0;
    while top < 32 {
        let mut xor = 0u32;
        let mut bit = 0;
        while bit < 5 {
            if (top & (1 << bit)) != 0 {
                xor ^= GEN[bit];
            }
            bit += 1;
        }
        table[top] = xor;
        top += 1;
    }
    table
};

#[inline]
const fn polymod_step(chk: u32, v: u8) -> u32 {
    (((chk & 0x01ff_ffff) << 5) ^ (v as u32)) ^ POLYMOD_GEN[((chk >> 25) & 0x1f) as usize]
}

/// The Bech32 checksum state after `hrp`, the same for every address of a chain.
pub(crate) const fn hrp_polymod(hrp: &[u8]) -> u32 {
    let mut chk = 1u32;
    let mut i = 0;
    while i < hrp.len() {
        chk = polymod_step(chk, hrp[i] >> 5);
        i += 1;
    }
    chk = polymod_step(chk, 0);
    let mut i = 0;
    while i < hrp.len() {
        chk = polymod_step(chk, hrp[i] & 0x1f);
        i += 1;
    }
    chk
}

/// Writes a lowercase Bech32 (witness v0) or Bech32m (witness v1+) segwit address for `program`
/// (up to 40 bytes) directly into `dst` (at least 76 bytes) from the chain's HRP checksum state,
/// returning the number of bytes written.
pub(crate) fn write_bech32_segwit_into(version: u8, program: &[u8], dst: &mut [u8]) -> usize {
    // `bcrt` (4) + `1` (1) + version (1) + 64 data chars (40 B) + 6 checksum = 76 B.
    debug_assert!(version <= 16 && program.len() <= 40 && dst.len() >= 76);
    let chain = crate::chain();
    let (hrp, mut chk) = (chain.hrp.as_bytes(), chain.hrp_polymod);
    dst[..hrp.len()].copy_from_slice(hrp);
    dst[hrp.len()] = b'1';
    let mut pos = hrp.len() + 1;

    chk = polymod_step(chk, version);
    dst[pos] = BECH32_CHARSET[usize::from(version)];
    pos += 1;

    let (chunks, rem) = program.as_chunks::<5>();
    for &[b0, b1, b2, b3, b4] in chunks {
        let groups = [
            b0 >> 3,
            ((b0 & 0x07) << 2) | (b1 >> 6),
            (b1 >> 1) & 0x1f,
            ((b1 & 0x01) << 4) | (b2 >> 4),
            ((b2 & 0x0f) << 1) | (b3 >> 7),
            (b3 >> 2) & 0x1f,
            ((b3 & 0x03) << 3) | (b4 >> 5),
            b4 & 0x1f,
        ];
        for v in groups {
            chk = polymod_step(chk, v);
            dst[pos] = BECH32_CHARSET[usize::from(v)];
            pos += 1;
        }
    }
    let mut acc = 0u32;
    let mut bits = 0u32;
    for &byte in rem {
        acc = (acc << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let v = ((acc >> bits) & 0x1f) as u8;
            chk = polymod_step(chk, v);
            dst[pos] = BECH32_CHARSET[usize::from(v)];
            pos += 1;
        }
    }
    if bits > 0 {
        let v = ((acc << (5 - bits)) & 0x1f) as u8;
        chk = polymod_step(chk, v);
        dst[pos] = BECH32_CHARSET[usize::from(v)];
        pos += 1;
    }

    for _ in 0..6 {
        chk = polymod_step(chk, 0);
    }
    let polymod = chk
        ^ if version == 0 {
            BECH32_CONST
        } else {
            BECH32M_CONST
        };
    for i in 0..6 {
        let v = ((polymod >> (5 * (5 - i))) & 0x1f) as usize;
        dst[pos + i] = BECH32_CHARSET[v];
    }
    pos + 6
}

/// Appends the standard address string (P2PKH, P2SH, P2WPKH, P2WSH, P2TR, P2A) into `out` via
/// stack buffers and returns `true`, or leaves `out` untouched and returns `false` for P2PK and
/// non-address scripts.
fn write_address(script: &Script, output_type: OutputType, out: &mut Vec<u8>) -> bool {
    let bytes = script.as_bytes();
    let chain = crate::chain();
    match (output_type, bytes.len()) {
        (OutputType::P2PKH, 25) => {
            write_base58check(chain.base58.0, &bytes[3..23], out);
            true
        }
        (OutputType::P2SH, 23) => {
            write_base58check(chain.base58.1, &bytes[2..22], out);
            true
        }
        (OutputType::P2WPKH, 22)
        | (OutputType::P2WSH, 34)
        | (OutputType::P2TR, 34)
        | (OutputType::P2A, 4) => {
            let version = u8::from(!matches!(output_type, OutputType::P2WPKH | OutputType::P2WSH));
            let mut buf = [0; 76];
            let len = write_bech32_segwit_into(version, &bytes[2..], &mut buf);
            out.extend_from_slice(&buf[..len]);
            true
        }
        _ => false,
    }
}

/// Appends `,"scriptpubkey_address":"<addr>"` directly into `out` for standard address scripts
/// (excluding P2PK, which Esplora omits here).
pub(crate) fn write_script_address_field(
    script: &Script,
    output_type: OutputType,
    out: &mut Vec<u8>,
) {
    let start = out.len();
    out.extend_from_slice(b",\"scriptpubkey_address\":\"");
    if write_address(script, output_type, out) {
        out.push(b'"');
    } else {
        out.truncate(start);
    }
}

impl FromStr for Address {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match AddressBytes::parse(s, None) {
            Ok(_) | Err(Error::WrongAddrType) => Ok(Self(s.to_string())),
            Err(error) => Err(error),
        }
    }
}

#[cfg(feature = "storage")]
impl Formattable for Address {
    fn write_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self.0.as_bytes());
    }

    fn fmt_json(&self, buf: &mut Vec<u8>) {
        buf.push(b'"');
        self.write_to(buf);
        buf.push(b'"');
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
