use bitview_primitives::Timestamp;
use serde_json::json;

use super::FORMAT;

/// The only format so far. Another one starts with new files: those there stay as they are.
pub const VERSION: u32 = 1;

/// A file's first line: who observed, and with what. `format.txt` goes with it, so that a file can
/// be read with nothing else.
pub struct Start {
    pub format: u32,
    /// The server that saw the queue, by the name its block audits carry.
    pub observer: String,
    pub bitview: String,
    pub chain: String,
    /// The node's own name and release; none when it wouldn't say.
    pub node: Option<String>,
    /// The bytes the node lets its queue take, past which it drops the lowest rates.
    pub max_mempool: Option<u64>,
    /// Payments that came in before it are counted by UTC day, later ones by hour.
    pub hourly_from: Timestamp,
}

impl Start {
    pub fn encode(&self) -> Vec<u8> {
        let Self { format, observer, bitview, chain, node, max_mempool, hourly_from } = self;
        let mut line = json!({
            "format": format,
            "observer": observer,
            "bitview": bitview,
            "chain": chain,
            "node": node,
            "max_mempool": max_mempool,
            "hourly_from": **hourly_from,
            "about": FORMAT,
        })
        .to_string()
        .into_bytes();
        line.push(b'\n');
        line
    }
}
