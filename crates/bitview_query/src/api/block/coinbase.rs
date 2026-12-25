use bitcoin::{
    Script,
    opcodes::all::{OP_PUSHNUM_1, OP_PUSHNUM_16},
};
use bitview_primitives::{Address, Height, Hex, OutputType, RawTx, Timestamp, Weight};

/// The coinbase fields of the extended (`v1`) block rows.
pub(super) struct Coinbase {
    /// Hex-encoded scriptsig bytes.
    pub(super) raw_hex: Hex,
    /// Primary payout address (the first output's that has one).
    pub(super) primary_address: Option<Address>,
    /// The payout addresses, each once, in output order.
    pub(super) addresses: Vec<Address>,
    /// Payout-output `asm` (first non-OP_RETURN output, or first output).
    pub(super) payout_asm: String,
    /// Scriptsig bytes as chars, one per byte (U+0000 to U+00FF).
    pub(super) scriptsig_ascii: String,
    /// Raw scriptsig bytes (used for Datum miner-name parsing).
    pub(super) scriptsig_bytes: Vec<u8>,
    /// On-disk total size of the coinbase tx.
    pub(super) total_size: usize,
    pub(super) weight: Weight,
    pub(super) lock_time: u32,
    /// The first input's sequence.
    pub(super) sequence: u32,
}

impl Coinbase {
    /// Parse a coinbase zero-copy from a raw byte prefix. Returns `None` when the coinbase
    /// extends past `bytes` or is malformed.
    pub(super) fn parse_prefix(bytes: &[u8]) -> Option<Self> {
        let tx = RawTx::parse_prefix(bytes)?;
        let total_size = tx.total_size();
        let weight = Weight::from(tx.weight());
        let lock_time = tx.lock_time();
        let (sequence, scriptsig_slice) = match tx.vins().next() {
            Some(vin) => (vin.sequence, vin.script_sig),
            None => (u32::MAX, &[][..]),
        };
        let raw_hex = Hex::from(scriptsig_slice);
        let scriptsig_ascii: String = scriptsig_slice.iter().map(|&b| char::from(b)).collect();
        let scriptsig_bytes = scriptsig_slice.to_vec();

        let mut addresses = Vec::with_capacity(tx.vout_count().min(4));
        let mut payout_script: Option<&Script> = None;
        let mut first_script: Option<&Script> = None;
        for vout in tx.vouts() {
            let script = Script::from_bytes(vout.script_pubkey);
            if first_script.is_none() {
                first_script = Some(script);
            }
            if payout_script.is_none() && !script.is_op_return() {
                payout_script = Some(script);
            }
            if let Some(addr) = Address::from_standard_script(script, OutputType::from(script))
                && !addresses.contains(&addr)
            {
                addresses.push(addr);
            }
        }
        let primary_address = addresses.first().cloned();
        let payout_asm = payout_script
            .or(first_script)
            .map(Script::to_asm_string)
            .unwrap_or_default();

        Some(Coinbase {
            raw_hex,
            primary_address,
            addresses,
            payout_asm,
            scriptsig_ascii,
            scriptsig_bytes,
            total_size,
            weight,
            lock_time,
            sequence,
        })
    }

    /// Parse OCEAN DATUM protocol miner names from a coinbase scriptsig.
    ///
    /// Layout: `[height_len][height_bytes][tags_push][tags_bytes...]`.
    /// `tags_push` is either a direct push length (`<= 0x4b`) or
    /// `OP_PUSHDATA1 (0x4c)` followed by a length byte. `tags_bytes` is
    /// split on `0x0F` and each segment is sanitized to ASCII alphanumeric
    /// plus space.
    ///
    /// Any structural mismatch (truncation, missing fields) returns `None`.
    /// `OP_PUSHDATA2`/`OP_PUSHDATA4` are not handled: OCEAN's tag lists fit in 255 bytes.
    pub(super) fn datum_miner_names(scriptsig: &[u8]) -> Option<Vec<String>> {
        if scriptsig.is_empty() {
            return None;
        }

        // Skip BIP34 height push: first byte is length of height data
        let height_len = scriptsig[0] as usize;
        let mut tag_len_idx = 1 + height_len;
        if tag_len_idx >= scriptsig.len() {
            return None;
        }

        // Read tags payload length (may use OP_PUSHDATA1 for >75 bytes)
        let mut tags_len = scriptsig[tag_len_idx] as usize;
        if tags_len == 0x4c {
            tag_len_idx += 1;
            if tag_len_idx >= scriptsig.len() {
                return None;
            }
            tags_len = scriptsig[tag_len_idx] as usize;
        }

        let tag_start = tag_len_idx + 1;
        if tag_start + tags_len > scriptsig.len() {
            return None;
        }

        let tag_bytes = &scriptsig[tag_start..tag_start + tags_len];
        let names: Vec<String> = tag_bytes
            .split(|&b| b == 0x0f)
            .map(|seg| {
                seg.iter()
                    .filter(|&&b| b.is_ascii_alphanumeric() || b == b' ')
                    .map(|&b| b as char)
                    .collect::<String>()
            })
            .filter(|s| !s.trim().is_empty())
            .collect();

        if names.is_empty() { None } else { Some(names) }
    }

    /// Whether the scriptsig's tag after the height reads `Sv2/pool/miner/` (either name may be
    /// empty), as mempool's `isSv2Coinbase` reads it: a direct push, a `PUSHDATA1`, or DMND's
    /// bytes between two 0x00.
    pub(super) fn sv2(scriptsig: &[u8]) -> bool {
        Self::tag(scriptsig)
            .and_then(|tag| tag.strip_prefix(b"Sv2/"))
            .is_some_and(|names| names.iter().filter(|&&byte| byte == b'/').nth(1).is_some())
    }

    /// The bytes of the push after the height alone: a later push can't supply its separators.
    fn tag(scriptsig: &[u8]) -> Option<&[u8]> {
        // BIP34's minimal push writes a height up to 16 as its opcode alone, with no data byte.
        let small_height = OP_PUSHNUM_1.to_u8()..=OP_PUSHNUM_16.to_u8();
        let (&first, rest) = scriptsig.split_first()?;
        let height_len = if small_height.contains(&first) { 0 } else { first as usize };
        let (&lead, rest) = rest.get(height_len..)?.split_first()?;
        match lead {
            0x00 => rest.split(|&byte| byte == 0x00).next().filter(|tag| tag.len() < rest.len()),
            0x01..=0x4b => rest.get(..lead as usize),
            0x4c => {
                let (&len, rest) = rest.split_first()?;
                rest.get(..len as usize)
            }
            _ => None,
        }
    }

    /// Whether the coinbase follows BIP54: its lock time is the height minus one and its input's
    /// sequence isn't final. Null before the first block that did (mempool.space's cutoff).
    pub(super) fn bip54(
        height: Height,
        timestamp: Timestamp,
        lock_time: u32,
        sequence: u32,
    ) -> Option<bool> {
        const FIRST_BIP54_COINBASE: u32 = 1_771_507_776;
        (*timestamp >= FIRST_BIP54_COINBASE).then(|| {
            let height = u32::from(height);
            height > 0 && lock_time == height - 1 && sequence != u32::MAX
        })
    }
}
