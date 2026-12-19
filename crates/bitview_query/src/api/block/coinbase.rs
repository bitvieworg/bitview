use bitcoin::{Address as BitcoinAddress, Script};
use brk_types::{Address, Height, Hex, OutputType, RawTx, Timestamp, Weight};

/// The coinbase fields of the extended (`v1`) block rows.
pub(super) struct Coinbase {
    /// Hex-encoded scriptsig bytes.
    pub(super) raw_hex: Hex,
    /// Primary payout address (first non-duplicate output address).
    pub(super) primary_address: Option<Address>,
    /// Deduped payout address list (consecutive duplicates collapsed).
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

fn script_address(script: &Script) -> Option<Address> {
    let ty = OutputType::from(script);
    if let Some(addr) = Address::from_standard_script(script, ty) {
        return Some(addr);
    }
    // Cover future witness versions that `write_address` does not encode.
    if matches!(ty, OutputType::UnknownScript) {
        return BitcoinAddress::from_script(script, brk_types::chain().network)
            .ok()
            .map(|a| Address::from(a.to_string()));
    }
    None
}

impl Coinbase {
    /// Parse a coinbase zero-copy from a raw byte prefix. Returns `None` when the coinbase
    /// extends past `bytes` (or is malformed) so the caller can read more bytes from `.blk`.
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
            if let Some(addr) = script_address(script) {
                addresses.push(addr);
            }
        }
        // Collapse consecutive duplicates only: padding outputs to the same
        // payout get merged, multi-payout pools keep distinct order.
        addresses.dedup();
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
