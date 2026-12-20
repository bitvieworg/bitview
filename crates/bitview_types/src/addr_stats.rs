use std::io::Write;

use brk_types::{Address, AddressMempoolStats, OutputType, Sats};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::AddressChainStats;

/// Address information compatible with mempool.space API format.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressStats {
    /// Bitcoin address, or the hex public key of a P2PK output
    #[schemars(
        example = "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f"
    )]
    pub address: Address,

    /// Output script type
    pub address_type: OutputType,

    /// Statistics for confirmed transactions on the blockchain
    pub chain_stats: AddressChainStats,

    /// Statistics for unconfirmed transactions in the mempool
    pub mempool_stats: AddressMempoolStats,

    /// Total current balance in satoshis, including pending (unconfirmed) mempool changes
    pub balance: Sats,
}

impl AddressStats {
    /// Serializes directly to compact JSON, byte-identical to `serde_json::to_vec`.
    pub fn to_json_vec(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(420 + self.address.len());
        let mut int_buf = itoa::Buffer::new();
        let c = &self.chain_stats;
        let m = &self.mempool_stats;

        out.extend_from_slice(b"{\"address\":");
        write_json_str(&mut out, self.address.as_str());
        out.extend_from_slice(b",\"address_type\":\"");
        let _ = write!(out, "{}", self.address_type);
        out.extend_from_slice(b"\",\"chain_stats\":{\"balance\":");
        out.extend_from_slice(int_buf.format(u64::from(c.balance)).as_bytes());
        out.extend_from_slice(b",\"funded_txo_count\":");
        out.extend_from_slice(int_buf.format(c.funded_txo_count).as_bytes());
        out.extend_from_slice(b",\"funded_txo_sum\":");
        out.extend_from_slice(int_buf.format(u64::from(c.funded_txo_sum)).as_bytes());
        out.extend_from_slice(b",\"spent_txo_count\":");
        out.extend_from_slice(int_buf.format(c.spent_txo_count).as_bytes());
        out.extend_from_slice(b",\"spent_txo_sum\":");
        out.extend_from_slice(int_buf.format(u64::from(c.spent_txo_sum)).as_bytes());
        out.extend_from_slice(b",\"tx_count\":");
        out.extend_from_slice(int_buf.format(c.tx_count).as_bytes());
        out.extend_from_slice(b",\"type_index\":");
        match c.type_index {
            Some(ti) => out.extend_from_slice(int_buf.format(u32::from(ti)).as_bytes()),
            None => out.extend_from_slice(b"null"),
        }
        out.extend_from_slice(b",\"realized_price\":");
        match c.realized_price {
            Some(price) => price.write_json(&mut out),
            None => out.extend_from_slice(b"null"),
        }
        out.extend_from_slice(b"},\"mempool_stats\":{\"balance_delta\":");
        out.extend_from_slice(int_buf.format(i64::from(m.balance_delta)).as_bytes());
        out.extend_from_slice(b",\"funded_txo_count\":");
        out.extend_from_slice(int_buf.format(m.funded_txo_count).as_bytes());
        out.extend_from_slice(b",\"funded_txo_sum\":");
        out.extend_from_slice(int_buf.format(u64::from(m.funded_txo_sum)).as_bytes());
        out.extend_from_slice(b",\"spent_txo_count\":");
        out.extend_from_slice(int_buf.format(m.spent_txo_count).as_bytes());
        out.extend_from_slice(b",\"spent_txo_sum\":");
        out.extend_from_slice(int_buf.format(u64::from(m.spent_txo_sum)).as_bytes());
        out.extend_from_slice(b",\"tx_count\":");
        out.extend_from_slice(int_buf.format(m.tx_count).as_bytes());
        out.extend_from_slice(b"},\"balance\":");
        out.extend_from_slice(int_buf.format(u64::from(self.balance)).as_bytes());
        out.push(b'}');
        out
    }
}

#[inline]
fn write_json_str(out: &mut Vec<u8>, s: &str) {
    if s.bytes().all(|b| b >= 0x20 && b != b'"' && b != b'\\') {
        out.push(b'"');
        out.extend_from_slice(s.as_bytes());
        out.push(b'"');
    } else {
        serde_json::to_writer(&mut *out, s).expect("string serializes");
    }
}
