use bitview_error::{Error, Result};
use bitview_primitives::Timestamp;
use serde::Deserialize;
use serde_json::{from_slice, json};

use super::{FORMAT, row::Row, table::Table, varint::take};

/// The only format so far. Another one starts with new files: those there stay as they are.
pub const VERSION: u32 = 1;

/// A file's first line: who observed, and with what. `format.txt` goes with it, so that a file can
/// be read with nothing else.
#[derive(Clone, Deserialize)]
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

/// A file of the record, read back.
pub struct MinuteFile {
    pub start: Start,
    pub rows: Vec<Row>,
}

impl MinuteFile {
    /// Every row of `bytes` but a last one cut short.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let end = bytes.iter().position(|&byte| byte == b'\n').ok_or(Error::Internal("A minute file without its first line"))?;
        let start: Start = from_slice(&bytes[..end])?;
        if start.format != VERSION {
            return Err(Error::Internal("A minute file of a format this release doesn't read"));
        }
        let mut rest = &bytes[end + 1..];
        let mut rows = Vec::new();
        while let Some(row) = take(&mut rest)
            .and_then(|length| usize::try_from(length).ok())
            .and_then(|length| rest.split_off(..length))
        {
            rows.push(Row::decode(row).ok_or(Error::Internal("A minute row that doesn't read"))?);
        }
        Ok(Self { start, rows })
    }
}

/// The queue as the rows tell it, one after the other.
#[derive(Default)]
pub struct Queue(Table);

impl Queue {
    /// Moves to the end of `row`, the one after the last. Fails when the queue it holds whole isn't
    /// the one the changes lead to.
    pub fn follow(&mut self, row: &Row) -> Result<&Table> {
        if let Some(changes) = &row.changes {
            for (table, sign) in changes.signed() {
                self.0.merge(table, sign);
            }
            if row.whole.as_ref().is_some_and(|whole| whole.cells() != self.0.cells()) {
                return Err(Error::Internal("A minute file whose changes don't lead to its whole queue"));
            }
        } else if let Some(whole) = &row.whole {
            self.0 = whole.clone();
        }
        Ok(&self.0)
    }
}
