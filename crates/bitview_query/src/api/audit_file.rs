//! Block audits as text files: what a server answers of its own, and what another server, or the
//! same one after losing them, takes into its gaps ([`AuditStore::import`]).
//!
//! A file holds a server's audits of 100 heights. Its first line is [`HEADER`]; each other one is
//! a block's, ascending, in the header's tab-separated columns:
//!
//! - `match_rate` is in percent, `expected_fees` in sats, `similarity` a fraction.
//! - `missing`, `fresh` and `conflicting` are the expected transactions the block left out, `;`
//!   between items: `+2:7,12-15` is the transactions at positions 7 and 12 to 15 of the block two
//!   heights up, which mined them; one no block mined within [`MINED_WITHIN`] is its txid.
//! - `added`, `unseen` and `replacing` are positions in the block itself.
//! - `-` is none.
//!
//! The block's time and its transactions' ids are the chain's, and aren't repeated.
//!
//! [`AuditStore::import`]: bitview_mempool::audit::AuditStore::import

use std::{collections::HashMap, fmt::Write, hash::Hasher, str::FromStr};

use bitview_mempool::audit::{Audit, Difference, Expected, ImportedAudit, Mined, Summary};
use bitview_primitives::{BlockHash, Height, TagHasher, Txid};
use rustc_hash::FxHashMap;
use vecdb::ReadableVec;

use crate::{Error, OptionData, Query, ReadPin, Result, check_bound, read_sorted};

/// Names the format, its version and its columns: a file starting otherwise is refused whole.
const HEADER: &str = "# bitview-audits 1: height hash observer match_rate expected_fees expected_weight similarity \
    missing fresh conflicting added unseen replacing";
const COLUMNS: usize = 13;

/// The heights a file covers, from a multiple of it.
const FILE_BLOCKS: usize = 100;

/// How many blocks later a transaction left out is still looked for, about six hours: nearly all
/// are mined by then, and a position takes a few bytes where a txid takes 64. A block's line waits
/// until the last of them is below the reorg window, so it never changes.
const MINED_WITHIN: usize = 36;

const LEFT_OUT: [Expected; 3] = [Expected::Missing, Expected::Fresh, Expected::Conflict];
const MINED: [u8; 3] = [Mined::ADDED, Mined::UNSEEN, Mined::CONFLICT];

/// The audits of one file, before it is written.
pub struct ResolvedAuditFile {
    audits: Vec<Summary>,
    observer: String,
}

impl ResolvedAuditFile {
    /// Identifies the file: a block's line follows from its hash and the observer, as its first
    /// audit stays.
    pub fn identity(&self) -> u64 {
        let mut hasher = TagHasher::default();
        self.audits.iter().for_each(|summary| hasher.write(&*summary.hash));
        hasher.write(self.observer.as_bytes());
        hasher.finish()
    }

    /// Whether every block it covers has its line, so no later one joins it.
    pub fn is_complete(&self) -> bool {
        self.audits.len() == FILE_BLOCKS
    }
}

impl Query {
    /// This server's own audits of the 100 blocks from `start`, those deep enough to have a line.
    pub fn resolve_audit_file(&self, start: Height) -> Result<ResolvedAuditFile> {
        let begin = usize::from(start);
        if !begin.is_multiple_of(FILE_BLOCKS) {
            return Err(Error::InvalidParam(format!("A file of block audits starts at a multiple of {FILE_BLOCKS}")));
        }
        let pin = self.pin_safe_lengths()?;
        let settled = pin.lengths().reorg_cutoff().map_or(0, usize::from);
        let end = begin + FILE_BLOCKS;
        check_bound(&pin, end + MINED_WITHIN, settled + 1)?;
        let end = end.min(settled.saturating_sub(MINED_WITHIN));
        let audits = if begin < end { self.audit_range(begin, end, &pin)? } else { Vec::new() };
        let own: Vec<_> = audits.into_iter().flatten().filter(|summary| !summary.imported).collect();
        if own.is_empty() {
            return Err(Error::NotFound(format!("This server has no audit of its own in the {FILE_BLOCKS} blocks from {start}")));
        }
        Ok(ResolvedAuditFile { audits: own, observer: self.audit_reader().data()?.observer().to_owned() })
    }

    pub fn audit_file(&self, ResolvedAuditFile { audits: summaries, observer }: ResolvedAuditFile) -> Result<String> {
        let reader = self.audit_reader().data()?;
        let differences = summaries.iter()
            .map(|summary| reader.difference(summary)?.data())
            .collect::<Result<Vec<_>>>()?;
        // One pass over the blocks after the audited ones: far cheaper than an index lookup each.
        // Outsiders choose txids: std's keyed SipHash.
        let mut mined_at: HashMap<Txid, (usize, usize)> = differences.iter()
            .flat_map(|difference| &difference.expected)
            .map(|(txid, _)| (*txid, (0, 0)))
            .collect();
        let pin = self.pin_safe_lengths()?;
        let first = summaries.first().map_or(0, |summary| usize::from(summary.height));
        let last = summaries.last().map_or(0, |summary| usize::from(summary.height));
        for height in first + 1..=last + MINED_WITHIN {
            for (position, txid) in self.block_txids_by_height(height.into(), None, &pin)?.iter().enumerate() {
                if let Some(at) = mined_at.get_mut(txid) {
                    *at = (height, position);
                }
            }
        }
        let mut out = format!("{HEADER}\n");
        for (summary, difference) in summaries.iter().zip(&differences) {
            let _ = write!(
                out, "{}\t{}\t{observer}\t{}\t{}\t{}\t{}",
                summary.height, summary.hash, summary.match_percent(),
                u64::from(summary.expected_fees), u64::from(summary.expected_weight), summary.similarity,
            );
            let height = usize::from(summary.height);
            for kind in LEFT_OUT {
                let (mut mined, mut txids) = (Vec::new(), Vec::new());
                for (txid, _) in difference.expected.iter().filter(|(_, of)| *of == kind) {
                    match mined_at[txid] {
                        (at, position) if (height + 1..=height + MINED_WITHIN).contains(&at) => mined.push((at - height, position)),
                        _ => txids.push(txid.to_string()),
                    }
                }
                mined.sort_unstable();
                let mut items: Vec<_> = mined.chunk_by(|a, b| a.0 == b.0)
                    .map(|block| format!("+{}:{}", block[0].0, runs(block.iter().map(|(_, position)| *position))))
                    .collect();
                items.append(&mut txids);
                push_cell(&mut out, &items.join(";"));
            }
            for flag in MINED {
                let rows = difference.mined.iter().filter(|row| row.flags & flag != 0);
                push_cell(&mut out, &runs(rows.map(|row| usize::from(row.position))));
            }
            out.push('\n');
        }
        Ok(out)
    }

    /// The audits of a file that this server lacks, and why any line of it, or all, was refused.
    pub fn read_audit_file(&self, bytes: &[u8]) -> (Vec<ImportedAudit>, Option<String>) {
        let mut lines = str::from_utf8(bytes).unwrap_or_default().lines();
        if lines.next() != Some(HEADER) {
            return (Vec::new(), Some(format!("its first line isn't the one this version reads: {HEADER}")));
        }
        if !bytes.ends_with(b"\n") {
            return (Vec::new(), Some("it is cut short: its last line doesn't end".into()));
        }
        // A line of a few hundred bytes can name a block's worth of transactions, all held until the last line is read.
        if lines.clone().count() > FILE_BLOCKS {
            return (Vec::new(), Some(format!("it has more than {FILE_BLOCKS} audits")));
        }
        let (mut audits, mut refused, mut count) = (Vec::new(), None, 0);
        for (index, line) in lines.enumerate() {
            match self.read_audit(line) {
                Ok(audit) => audits.extend(audit),
                Err(error) => {
                    count += 1;
                    refused.get_or_insert_with(|| format!("line {}: {error}", index + 2));
                }
            }
        }
        (audits, refused.map(|first| format!("{count} of its lines, the first at {first}")))
    }

    /// A line's audit, or `None` when this server doesn't lack it.
    fn read_audit(&self, line: &str) -> Result<Option<ImportedAudit>> {
        let cells: Vec<_> = line.split('\t').collect();
        let Ok::<[&str; COLUMNS], _>(
            [height, hash, observer, match_rate, fees, weight, similarity, left_out @ .., added, unseen, replacing],
        ) = cells.try_into() else {
            return Err(invalid(format!("not {COLUMNS} columns")));
        };
        let height: Height = number::<u32>(height)?.into();
        let hash = BlockHash::try_from(hash).map_err(|_| invalid("not a block hash"))?;
        let pin = self.pin_safe_lengths()?;
        if self.block_hash_by_height(height, &pin)? != hash {
            return Err(invalid(format!("not this chain's block {height}")));
        }
        if observer.is_empty() || !observer.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(invalid("not an observer's name"));
        }
        if !self.audit_reader().data()?.lacks(hash, observer)? {
            return Ok(None);
        }
        let match_rate: f64 = number(match_rate)?;
        let summary = Summary {
            hash,
            height,
            timestamp: self.indexer().vecs().blocks.timestamp.collect_one(height).data()?,
            match_rate: if (0.0..=100.0).contains(&match_rate) { (match_rate * 100.0).round() as u16 } else { u16::MAX },
            expected_fees: number::<u64>(fees)?.into(),
            expected_weight: number::<u64>(weight)?.into(),
            similarity: number(similarity)?,
            imported: false,
        };
        if !summary.is_valid() {
            return Err(invalid("a rate, weight or similarity out of range"));
        }
        let mut expected = Vec::new();
        for (cell, kind) in left_out.into_iter().zip(LEFT_OUT) {
            expected.extend(self.read_left_out(cell, height, &pin)?.into_iter().map(|txid| (txid, kind)));
        }
        expected.sort_unstable_by_key(|(txid, _)| **txid);
        let (_, count) = self.block_tx_range(height, &pin)?;
        let mut flags = FxHashMap::<usize, u8>::default();
        for (cell, flag) in [added, unseen, replacing].into_iter().zip(MINED) {
            for position in positions(cell, count)? {
                *flags.entry(position).or_default() |= flag;
            }
        }
        let mut mined: Vec<_> = flags.into_iter().map(|(position, flags)| Mined { position: position as u16, flags }).collect();
        mined.sort_unstable_by_key(|row| row.position);
        let difference = Difference { expected, mined };
        if !difference.is_valid() {
            return Err(invalid("a transaction listed twice, or one that can't be"));
        }
        Ok(Some(ImportedAudit { observer: observer.to_owned(), audit: Audit { summary, difference } }))
    }

    /// The txids a cell of block `height`'s left-out transactions names. Its blocks rise, as the
    /// positions in each do: a cell can't name more transactions than there are.
    fn read_left_out(&self, cell: &str, height: Height, pin: &ReadPin) -> Result<Vec<Txid>> {
        let (mut rows, mut txids, mut last) = (Vec::new(), Vec::new(), 0);
        for item in cell.split(';').filter(|item| *item != "-") {
            if let Some((ahead, runs)) = item.strip_prefix('+').and_then(|item| item.split_once(':')) {
                let ahead: usize = number(ahead)?;
                if !(last + 1..=MINED_WITHIN).contains(&ahead) {
                    return Err(invalid(format!("+{ahead} isn't {} to {MINED_WITHIN} blocks later", last + 1)));
                }
                last = ahead;
                let (first, count) = self.block_tx_range((usize::from(height) + ahead).into(), pin)?;
                rows.extend(positions(runs, count)?.into_iter().map(|position| first + position));
            } else {
                txids.push(Txid::from_str(item).map_err(|_| invalid(format!("not a transaction: {item:.80}")))?);
            }
        }
        rows.sort_unstable();
        txids.extend(read_sorted(&self.indexer().vecs().transactions.txid, &rows)?);
        Ok(txids)
    }
}

fn invalid(reason: impl Into<String>) -> Error {
    Error::InvalidParam(reason.into())
}

fn number<T: FromStr>(text: &str) -> Result<T> {
    text.parse().map_err(|_| invalid(format!("not a number: {text:.80}")))
}

fn push_cell(out: &mut String, cell: &str) {
    out.push('\t');
    out.push_str(if cell.is_empty() { "-" } else { cell });
}

/// Ascending positions, each run of neighbours as its ends: `3,12-15`.
fn runs(positions: impl Iterator<Item = usize>) -> String {
    let positions: Vec<_> = positions.collect();
    let runs = positions.chunk_by(|a, b| a + 1 == *b).map(|run| match run {
        [one] => one.to_string(),
        _ => format!("{}-{}", run[0], run[run.len() - 1]),
    });
    runs.collect::<Vec<_>>().join(",")
}

/// The positions [`runs`] wrote, of a block of `count` transactions: rising, so never more.
fn positions(cell: &str, count: usize) -> Result<Vec<usize>> {
    let mut positions: Vec<usize> = Vec::new();
    for run in cell.split(',').filter(|run| *run != "-") {
        let (first, last) = run.split_once('-').unwrap_or((run, run));
        let (first, last): (usize, usize) = (number(first)?, number(last)?);
        if first > last || last >= count || positions.last().is_some_and(|before| *before >= first) {
            return Err(invalid(format!("{run:.80} isn't next in a block of {count} transactions")));
        }
        positions.extend(first..=last);
    }
    Ok(positions)
}
