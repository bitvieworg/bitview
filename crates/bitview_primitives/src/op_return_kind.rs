use std::fmt;
#[cfg(feature = "storage")]
use std::mem;

#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[cfg(feature = "storage")]
use vecdb::{Bytes, Error, Formattable, Pco, Result};

/// Expands the OP_RETURN kind catalog in [`OpReturnKind`] discriminant order: each variant, its
/// snake_case name (the serialized form and the op_return plugin's field), its display name, a few
/// plain words on what it is (the lead of its series' descriptions) and the description of the
/// series restricted to it.
#[macro_export]
macro_rules! with_op_return_kinds {
    ($callback:ident) => {
        $callback! {
            Runes => runes, "Runes",
                "Runes: tokens issued on Bitcoin.",
                "Restricted to OP_RETURN outputs classified as Runes by their payload opcode (`OP_13`), from the protocol's activation at block 840,000.",
            WitnessCommitment => witness_commitment, "Witness commitment",
                "Witness commitments: the SegWit fingerprint each block's coinbase carries.",
                "Restricted to OP_RETURN outputs that start with the BIP141 witness commitment header (a 36-byte push beginning `aa21a9ed`), which SegWit-era coinbases carry.",
            Veriblock => veriblock, "VeriBlock",
                "VeriBlock: another chain's proofs, anchored in Bitcoin (guessed by their size).",
                "Restricted to otherwise-unmarked OP_RETURN outputs with exactly 82 post-OP_RETURN bytes: a length heuristic for VeriBlock publications, not a protocol marker.",
            Omni => omni, "Omni",
                "Omni: tokens on Bitcoin, Tether's first home.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Omni marker `omni`.",
            Stacks => stacks, "Stacks",
                "Stacks: another chain, anchoring itself in Bitcoin.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with a Stacks marker, `X2` or `X1`. `X1` is counted though no source names it.",
            Blockstack => blockstack, "Blockstack",
                "Blockstack: names and identities, Stacks' forerunner. Since April 2025 most of the few counted are swap memos whose first letters match.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Blockstack marker `id`.",
            Colu => colu, "Colu",
                "Colu: colored coins, assets issued on Bitcoin.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Colu marker `CC`.",
            OpenAssets => open_assets, "Open Assets",
                "Open Assets: colored coins, assets issued on Bitcoin.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Open Assets marker: `OA`, then the bytes `0x01 0x00`.",
            Komodo => komodo, "Komodo",
                "Komodo: another chain's notarizations, anchored in Bitcoin (guessed by their size).",
                "Restricted to otherwise-unmarked OP_RETURN outputs with 36 to 38 post-OP_RETURN bytes: a length heuristic for Komodo notarizations, not a protocol marker.",
            Coinspark => coinspark, "CoinSpark",
                "CoinSpark: assets and messages on Bitcoin.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the CoinSpark marker `SPK`.",
            Poet => poet, "Po.et",
                "Po.et: proofs of authorship for published work.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Po.et marker `POET`.",
            Docproof => docproof, "DocProof",
                "DocProof: proofs that a document existed (Proof of Existence).",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Proof of Existence marker `DOCPROOF`.",
            Factom => factom, "Factom",
                "Factom: another chain's records, anchored in Bitcoin.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload is a Factom anchor: the marker `Fa` followed by a 6-byte directory-block height and a 32-byte Merkle root (40 bytes).",
            EternityWall => eternity_wall, "Eternity Wall",
                "Eternity Wall: messages written on Bitcoin. Reads too high: since April 2025 most are swap memos whose first letters match.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Eternity Wall marker `EW`.",
            Memo => memo, "Memo",
                "Memo: social posts written on Bitcoin. Most of what is counted is probably chance: the marker is two bytes, and was published for Bitcoin Cash.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with a Memo action prefix (byte 0x6d followed by 0x01 to 0x07 or 0x0c): a two-byte heuristic that can also match unrelated payloads.",
            Bitproof => bitproof, "Bitproof",
                "Bitproof: proofs that a document existed. Wrong for now: it counts outputs that begin with BP, none of them Bitproof's.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Bitproof marker.",
            Ascribe => ascribe, "Ascribe",
                "Ascribe: ownership records for digital art.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload starts with the Ascribe marker `ASCRIBESPOOL`.",
            Stampery => stampery, "Stampery",
                "Stampery: timestamps proving data existed.",
                "Restricted to OP_RETURN outputs whose first non-empty pushed payload is a Stampery anchor: `S` and a version digit, an optional 2-byte server identifier, then a 32- or 64-byte hash (34, 36, 66 or 68 bytes).",
            Bip47 => bip47, "BIP-47",
                "BIP-47: notifications that open payments to a reusable payment code.",
                "Restricted to OP_RETURN outputs whose one push is a BIP-47 payment code: 80 bytes after `OP_PUSHDATA1`, of version 1 or 2, with a compressed key's sign byte, a nonzero key and chain code, and its reserved last 13 bytes zero.",
            BareHash => bare_hash, "Bare hash",
                "Bare hashes: a lone 20- or 32-byte hash, often a timestamp of data.",
                "Restricted to OP_RETURN outputs classified as bare hashes because their first non-empty pushed payload is 20 or 32 bytes, OpenTimestamps calendars' commitments among them.",
            Text => text, "Text",
                "Text: readable messages.",
                "Restricted to otherwise-unclassified OP_RETURN outputs whose first non-empty pushed payload is at least four bytes and at least 90% printable ASCII. Readable texts that begin with `BP` are not here: they are counted as Bitproof's.",
            Empty => empty, "Empty",
                "Empty: OP_RETURN outputs carrying no data.",
                "Restricted to OP_RETURN outputs with no non-empty pushed payload.",
            Unknown => unknown, "Unknown",
                "Unknown: data of no recognized kind.",
                "Restricted to OP_RETURN outputs that do not match another recognized payload kind.",
        }
    };
}

macro_rules! op_return_kinds {
    ($($kind:ident => $name:ident, $display:literal, $lead:literal, $description:literal,)+) => {
        /// Protocol or format detected in an OP_RETURN output.
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Serialize,
            Deserialize,
            Hash,
        )]
        #[cfg_attr(feature = "schemars", derive(JsonSchema))]
        #[serde(rename_all = "snake_case")]
        #[repr(u8)]
        pub enum OpReturnKind {
            $($kind,)+
        }

        /// The snake_case name, the serialized form.
        impl AsRef<str> for OpReturnKind {
            fn as_ref(&self) -> &str {
                match self {
                    $(Self::$kind => stringify!($name),)+
                }
            }
        }

        impl fmt::Display for OpReturnKind {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                fmt::Display::fmt(self.as_ref(), f)
            }
        }

        pub const OP_RETURN_KIND_COUNT: usize = [$(OpReturnKind::$kind),+].len();

        /// Each kind's snake_case name and display name, in discriminant order.
        pub const OP_RETURN_KIND_NAMES: [(&str, &str); OP_RETURN_KIND_COUNT] =
            [$((stringify!($name), $display)),+];
    };
}

with_op_return_kinds!(op_return_kinds);

impl OpReturnKind {
    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether it issues or moves tokens. Every kind is named, so that a new one has to say.
    pub fn is_token(self) -> bool {
        match self {
            Self::Runes | Self::Omni | Self::Colu | Self::OpenAssets | Self::Coinspark => true,
            Self::WitnessCommitment
            | Self::Veriblock
            | Self::Stacks
            | Self::Blockstack
            | Self::Komodo
            | Self::Poet
            | Self::Docproof
            | Self::Factom
            | Self::EternityWall
            | Self::Memo
            | Self::Bitproof
            | Self::Ascribe
            | Self::Stampery
            | Self::Bip47
            | Self::BareHash
            | Self::Text
            | Self::Empty
            | Self::Unknown => false,
        }
    }
}

#[cfg(feature = "storage")]
impl Formattable for OpReturnKind {
    const TEXT: bool = true;

    #[inline(always)]
    fn write_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self.as_ref().as_bytes());
    }
}

#[cfg(feature = "storage")]
// SAFETY: `Array` is `[u8; size_of::<Self>()]`, so `to_bytes` returns exactly the bytes per
// value the contract requires; the values are encoded, not in native layout.
unsafe impl Bytes for OpReturnKind {
    type Array = [u8; size_of::<Self>()];

    #[inline]
    fn to_bytes(&self) -> Self::Array {
        [*self as u8]
    }

    #[inline]
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::validate_length(bytes)?;
        let value = bytes[0];
        if usize::from(value) >= OP_RETURN_KIND_COUNT {
            return Err(Error::InvalidArgument("invalid OpReturnKind"));
        }
        // SAFETY: We validated that value is a valid variant.
        Ok(unsafe { mem::transmute::<u8, Self>(value) })
    }
}

// SAFETY: The non-transparent conversion validates every decoded discriminant.
#[cfg(feature = "storage")]
unsafe impl Pco for OpReturnKind {
    type NumberType = u8;

    #[inline(always)]
    fn to_number(self) -> Self::NumberType {
        self as u8
    }

    #[inline(always)]
    fn from_number(value: Self::NumberType) -> Result<Self> {
        Self::from_bytes(&[value])
    }
}
