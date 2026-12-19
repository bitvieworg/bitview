use crate::{Amount, columns, journal::Journal, journal_reader::JournalReader, util::invalid};
use std::{io::Result, path::Path};

/// A spend record's fixed part: block hash, total spent, row count.
const HEADER: usize = 52;
/// The record format's revision, stored above the producer's 32-bit version: a new one rebuilds
/// the journal but leaves its version, and so what was derived from it, alone (0: fixed 16-byte
/// rows, 1: PCO columns).
const FORMAT: u64 = 1 << 32;

/// Decoded spend rows: origins, counts, sats.
pub(crate) type Rows = (Vec<u32>, Vec<u64>, Vec<u64>);

/// Reusable scratch buffers for encoding spend records in parallel or in place.
#[derive(Default)]
pub struct SpendEncoder {
    keys: Vec<u32>,
    values: Vec<u64>,
}
impl SpendEncoder {
    /// Appends one encoded spend record for `height` into `out` from rows strictly ascending by
    /// origin.
    pub fn encode(
        &mut self,
        height: usize,
        hash: [u8; 32],
        rows: &[(u32, Amount)],
        out: &mut Vec<u8>,
    ) -> Result<()> {
        let mut total = Amount::default();
        for &(origin, amount) in rows {
            if origin as usize > height || amount.count == 0 {
                return Err(invalid("invalid spent origin"));
            }
            total = total.checked_add(amount)?;
        }
        out.extend_from_slice(&hash);
        out.extend_from_slice(&total.encode());
        out.extend_from_slice(&(rows.len() as u32).to_le_bytes());
        if !rows.is_empty() {
            self.keys.clear();
            self.keys.extend(rows.iter().map(|&(origin, _)| origin));
            columns::put_keys(out, &mut self.keys)?;
            let fields: [fn(&Amount) -> u64; 2] = [|a| a.count, |a| a.sats];
            for field in fields {
                self.values.clear();
                self.values.extend(rows.iter().map(|(_, amount)| field(amount)));
                columns::put(out, &self.values)?;
            }
        }
        Ok(())
    }
}

/// Per-block spent amounts grouped by the height of the outputs they spend.
pub struct Spends {
    journal: Journal,
}
impl Spends {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            journal: Journal::open(&path.join("spends"))?,
        })
    }
    pub(crate) fn open_reader(path: &Path) -> Result<Self> {
        Ok(Self {
            journal: Journal::open_reader(&path.join("spends"))?,
        })
    }
    pub fn end(&self) -> usize {
        self.journal.len()
    }
    /// The producer's version, without the format's.
    pub fn version(&self) -> u64 {
        self.journal.version & u64::from(u32::MAX)
    }
    /// Starts over from genesis unless the journal holds `version` (32 bits) in this format.
    pub fn validate_version(&mut self, version: u64) -> Result<()> {
        if version >> 32 != 0 {
            return Err(invalid("spend journal version exceeds 32 bits"));
        }
        self.journal.validate_version(FORMAT | version)
    }
    pub fn truncate(&mut self, height: usize) -> Result<()> {
        self.journal.truncate(height)
    }
    pub fn commit(&mut self) -> Result<()> {
        self.journal.commit()
    }
    /// Journals a block's spent rows, sorting by origin first (tests only).
    #[cfg(test)]
    pub(crate) fn push(
        &mut self,
        hash: [u8; 32],
        rows: impl IntoIterator<Item = (u32, Amount)>,
    ) -> Result<()> {
        let mut rows: Vec<(u32, Amount)> = rows.into_iter().collect();
        rows.sort_unstable_by_key(|&(origin, _)| origin);
        let mut encoder = SpendEncoder::default();
        let mut buffer = Vec::new();
        encoder.encode(self.journal.len(), hash, &rows, &mut buffer)?;
        self.journal.push(&buffer)
    }
    /// Appends a record previously encoded by [`SpendEncoder`] for height `self.end()`.
    pub fn push_encoded(&mut self, record: &[u8]) -> Result<()> {
        self.journal.push(record)
    }
    pub(crate) fn cursor(&self, end: usize) -> JournalReader<'_> {
        JournalReader::new(&self.journal, end)
    }
    /// A record's block hash and total, its rows decoded into `rows` (origins, counts, sats);
    /// returns the row count.
    pub(crate) fn decode(record: &[u8], rows: &mut Rows) -> Result<([u8; 32], Amount, usize)> {
        if record.len() < HEADER {
            return Err(invalid("truncated spend record"));
        }
        let n = columns::word(record, 48)? as usize;
        let mut at = HEADER;
        if n > 0 {
            let (origins, counts, sats) = rows;
            if origins.len() < n {
                origins.resize(n, 0);
                counts.resize(n, 0);
                sats.resize(n, 0);
            }
            columns::take_keys(record, &mut at, &mut origins[..n])?;
            columns::take(record, &mut at, &mut counts[..n])?;
            columns::take(record, &mut at, &mut sats[..n])?;
        }
        if at != record.len() {
            return Err(invalid("trailing spend record bytes"));
        }
        Ok((
            record[..32].try_into().unwrap(),
            Amount::decode(&record[32..48]),
            n,
        ))
    }
    pub fn hash(&self, height: usize) -> Result<[u8; 32]> {
        let mut hash = [0; 32];
        self.journal.read_prefix(height, &mut hash)?;
        Ok(hash)
    }
}
