use std::{fmt, str::FromStr};

use bitcoin::{Script, ScriptBuf};
use bitview_error::Error;
use derive_more::{Deref, From};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::OutputType;
use crate::{AddressBytes, Hex, hashes::sha256d_checksum_21};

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
    /// Encodes a script that has an address, as [`write_address`] does, without
    /// `bitcoin::Address`; `None` for P2PK and the others.
    pub fn from_standard_script(script: &Script, output_type: OutputType) -> Option<Self> {
        let mut buf = [0u8; 76];
        write_address(script, output_type, &mut buf).map(|len| {
            Self(
                std::str::from_utf8(&buf[..len])
                    .expect("address is ASCII")
                    .to_owned(),
            )
        })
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
/// 58^2: two base-58 digits per LUT lookup (6.7 KiB, L1-resident).
const BASE58_POW2: u32 = 58 * 58;
/// 58^5, the largest power of 58 below 2^32: five digits per bucket.
const BASE58_POW5: u64 = 58 * 58 * 58 * 58 * 58;

const BASE58_2: [[u8; 2]; BASE58_POW2 as usize] = {
    let mut table = [[0u8; 2]; BASE58_POW2 as usize];
    let mut i = 0;
    while i < 58 {
        let mut j = 0;
        while j < 58 {
            table[i * 58 + j] = [BASE58[i], BASE58[j]];
            j += 1;
        }
        i += 1;
    }
    table
};

/// Base-58^5 decomposition of `2^(32*(6-i))` for `i` in `0..6`:
/// `2^(32*(6-i)) = sum_{j=i..7} BASE58_POW32[i][j] * (58^5)^(6-j)`.
/// Entries with `j < i` are always zero.
const BASE58_POW32: [[u64; 7]; 6] = {
    let mut table = [[0u64; 7]; 6];
    let mut cur = [0u64; 7];
    cur[6] = 1;
    let mut i = 6;
    while i > 0 {
        i -= 1;
        let mut carry = 0u64;
        let mut j = 7;
        while j > 0 {
            j -= 1;
            let v = (cur[j] << 32) + carry;
            cur[j] = v % BASE58_POW5;
            carry = v / BASE58_POW5;
        }
        assert!(carry == 0);
        table[i] = cur;
    }
    table
};

const _: () = {
    // Prove worst-case 25-byte input (`0xFF; 25`) never overflows `u64` in `encode_base58_25`
    // and fits strictly within 7 base-58^5 buckets (`2^200 < 58^35`).
    let u = [
        u8::MAX as u128,
        u32::MAX as u128,
        u32::MAX as u128,
        u32::MAX as u128,
        u32::MAX as u128,
        u32::MAX as u128,
        u32::MAX as u128,
    ];
    let mut carry = 0u128;
    let mut j = 7;
    while j > 0 {
        j -= 1;
        let mut acc = if j == 6 { u[6] } else { 0 };
        let mut i = 0;
        while i <= j && i < 6 {
            acc += u[i] * BASE58_POW32[i][j] as u128;
            i += 1;
        }
        assert!(acc + carry <= u64::MAX as u128);
        carry = (acc + carry) / BASE58_POW5 as u128;
    }
    assert!(carry == 0);
};

/// Base58Check of a version byte and a 20-byte hash, written directly into `dst` (at least 35
/// bytes) with zero heap allocations and zero runtime divisions: hashes via two single-block
/// `compress256` calls, projects the 200-bit integer into 7 base-58^5 buckets with compile-time
/// constant divisions, and formats two characters at a time through `BASE58_2`.
pub(crate) fn write_base58check_into(version: u8, hash: &[u8; 20], dst: &mut [u8]) -> usize {
    let checksum = sha256d_checksum_21(version, hash);
    encode_base58_25(version, hash, checksum, dst)
}

fn encode_base58_25(version: u8, hash: &[u8; 20], checksum: u32, dst: &mut [u8]) -> usize {
    debug_assert!(dst.len() >= 35);
    let u0 = u64::from(version);
    let u1 = u64::from(u32::from_be_bytes([hash[0], hash[1], hash[2], hash[3]]));
    let u2 = u64::from(u32::from_be_bytes([hash[4], hash[5], hash[6], hash[7]]));
    let u3 = u64::from(u32::from_be_bytes([hash[8], hash[9], hash[10], hash[11]]));
    let u4 = u64::from(u32::from_be_bytes([hash[12], hash[13], hash[14], hash[15]]));
    let u5 = u64::from(u32::from_be_bytes([hash[16], hash[17], hash[18], hash[19]]));
    let u6 = u64::from(checksum);

    let t = &BASE58_POW32;
    let s6 = u6
        + u5 * t[5][6]
        + u4 * t[4][6]
        + u3 * t[3][6]
        + u2 * t[2][6]
        + u1 * t[1][6]
        + u0 * t[0][6];
    let s5 =
        u5 * t[5][5] + u4 * t[4][5] + u3 * t[3][5] + u2 * t[2][5] + u1 * t[1][5] + u0 * t[0][5];
    let s4 = u4 * t[4][4] + u3 * t[3][4] + u2 * t[2][4] + u1 * t[1][4] + u0 * t[0][4];
    let s3 = u3 * t[3][3] + u2 * t[2][3] + u1 * t[1][3] + u0 * t[0][3];
    let s2 = u2 * t[2][2] + u1 * t[1][2] + u0 * t[0][2];
    let s1 = u1 * t[1][1] + u0 * t[0][1];
    let s0 = u0 * t[0][0];

    let c6 = s6 / BASE58_POW5;
    let b6 = (s6 - c6 * BASE58_POW5) as u32;
    let a5 = s5 + c6;
    let c5 = a5 / BASE58_POW5;
    let b5 = (a5 - c5 * BASE58_POW5) as u32;
    let a4 = s4 + c5;
    let c4 = a4 / BASE58_POW5;
    let b4 = (a4 - c4 * BASE58_POW5) as u32;
    let a3 = s3 + c4;
    let c3 = a3 / BASE58_POW5;
    let b3 = (a3 - c3 * BASE58_POW5) as u32;
    let a2 = s2 + c3;
    let c2 = a2 / BASE58_POW5;
    let b2 = (a2 - c2 * BASE58_POW5) as u32;
    let a1 = s1 + c2;
    let c1 = a1 / BASE58_POW5;
    let b1 = (a1 - c1 * BASE58_POW5) as u32;
    let b0 = (s0 + c1) as u32;

    let mut raw = [0u8; 35];
    for (chunk, v) in raw
        .as_chunks_mut::<5>()
        .0
        .iter_mut()
        .zip([b0, b1, b2, b3, b4, b5, b6])
    {
        let q1 = v / BASE58_POW2;
        let r0 = (v - q1 * BASE58_POW2) as usize;
        let q2 = q1 / BASE58_POW2;
        let r1 = (q1 - q2 * BASE58_POW2) as usize;
        chunk[0] = BASE58[q2 as usize];
        let p1 = BASE58_2[r1];
        chunk[1] = p1[0];
        chunk[2] = p1[1];
        let p0 = BASE58_2[r0];
        chunk[3] = p0[0];
        chunk[4] = p0[1];
    }

    let zeros = if version != 0 {
        0
    } else {
        let h_zeros = hash.iter().take_while(|&&b| b == 0).count();
        if h_zeros == 20 {
            21 + (checksum.leading_zeros() as usize / 8)
        } else {
            1 + h_zeros
        }
    };
    // Leading `b'1'`s already occupy `raw[..first_nonzero]` and `first_nonzero >= zeros` holds
    // for every 25-byte value (`2^(200 - 8z) <= 58^(35 - z)`), so the encoded string is one slice.
    let first_nonzero = raw.iter().position(|&b| b != b'1').unwrap_or(35);
    let start = first_nonzero - zeros;
    let len = 35 - start;
    dst[..len].copy_from_slice(&raw[start..35]);
    len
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

/// Writes the address string of a P2PKH, P2SH or witness program script (P2WPKH, P2WSH, P2TR, P2A
/// and those of v1 to v16 with no use yet) into `dst` and returns its length, or `None` for P2PK and
/// non-address scripts.
pub(crate) fn write_address(
    script: &Script,
    output_type: OutputType,
    dst: &mut [u8; 76],
) -> Option<usize> {
    let bytes = script.as_bytes();
    let chain = crate::chain();
    match (output_type, bytes.len()) {
        (OutputType::P2PKH, 25) => Some(write_base58check_into(
            chain.base58.0,
            bytes[3..23].try_into().unwrap(),
            dst,
        )),
        (OutputType::P2SH, 23) => Some(write_base58check_into(
            chain.base58.1,
            bytes[2..22].try_into().unwrap(),
            dst,
        )),
        (OutputType::P2WPKH, 22) | (OutputType::P2WSH, 34) => {
            Some(write_bech32_segwit_into(0, &bytes[2..], dst))
        }
        (OutputType::P2TR, 34) | (OutputType::P2A, 4) => {
            Some(write_bech32_segwit_into(1, &bytes[2..], dst))
        }
        (OutputType::UnknownScript, _) => match script.witness_version()?.to_num() {
            0 => None,
            version => Some(write_bech32_segwit_into(version, &bytes[2..], dst)),
        },
        _ => None,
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
