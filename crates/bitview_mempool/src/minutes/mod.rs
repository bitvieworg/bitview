//! A record of the queue, one row a minute, totals only: what the chain doesn't keep.
//!
#![doc = include_str!("format.txt")]

use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{BlockHash, FeeRate, Height, Timestamp, chain};
use bitview_rpc::Client;
use tracing::{info, warn};

mod file;
mod level;
mod row;
mod table;
mod varint;

use file::VERSION;
pub use file::{MinuteFile, Queue, Start};
pub use level::Level;
pub use row::{Answers, Changes, NextBlock, Row, SeenBlock};
pub use table::{Cell, Key, Table};

use crate::{
    Snapshot, TxRemoval,
    state::{Ancestry, Block, State, TxEntry},
    stores::TxStore,
};

const FORMAT: &str = include_str!("format.txt");
/// How long the queue may go without a look, and how late a row may be, in seconds.
const LATE: u32 = 10;
/// The days before a file's own whose payments are counted by the hour they came in.
const HOURLY_DAYS: u32 = 3;
const MINUTES_A_DAY: u32 = 1_440;

/// The record's writer, on the queue's own thread: it counts what comes and goes, and once a
/// minute, when no block waits to be answered for, walks the queue and adds a row to its file.
/// Without a place to keep the record ([`crate::Mempool::keep_minutes`]) it writes nothing.
#[derive(Default)]
pub(crate) struct Minutes {
    place: Option<Place>,
    /// None until the first row, and after a failure or a clock set back.
    open: Option<Open>,
    /// The last minute a row was due for.
    last: u32,
    /// The last look, and the last that saw the queue complete.
    now: Timestamp,
    looked: Option<Timestamp>,
    /// The tips met since the queue last followed the chain, the one it follows first, each with
    /// the second it was seen to come.
    tips: Vec<(BlockHash, Option<Timestamp>)>,
    /// The blocks found and taken back (`true`) since the last row.
    blocks: Vec<(BlockHash, bool, Option<Timestamp>)>,
    /// The payments that came since the last graph, the last in the store's order, and whether
    /// from a block taken back. Their level is known with the next graph, which ends the cycle that
    /// brought them: nothing in between can fail.
    came: Vec<bool>,
    failing: bool,
}

struct Place {
    dir: PathBuf,
    observer: String,
    bitview: String,
    exit: Exit,
}

/// A file being written, the queue its last row left, and what changed since.
struct Open {
    path: PathBuf,
    file: File,
    day: u32,
    queue: Table,
    changes: Changes,
    unseen: u32,
}

impl Minutes {
    pub fn new(dir: PathBuf, observer: String, bitview: String, exit: Exit) -> Self {
        Self { place: Some(Place { dir, observer, bitview, exit }), ..Self::default() }
    }

    /// A look at the node begins at `now`, its chain at `tip`.
    pub fn look(&mut self, now: Timestamp, tip: BlockHash) {
        self.now = now;
        if self.place.is_some() && self.tips.last().is_none_or(|(last, _)| *last != tip) {
            let seen = self.is_fresh().then_some(self.now);
            self.tips.push((tip, seen));
        }
    }

    /// Whether the last complete look is recent.
    fn is_fresh(&self) -> bool {
        self.looked.is_some_and(|at| self.now.saturating_sub(*at) <= LATE)
    }

    /// The queue moves from `before` to the chain of the last look, `path` as
    /// [`crate::steps::Confirmed::path`] gives it.
    pub fn follow(&mut self, before: &Ancestry, path: &[Block]) {
        let Some(&(tip, seen)) = self.tips.last() else { return };
        if before.tip() == Some(&tip) {
            return;
        }
        if let Some(fork) = path.first() {
            let left = before.blocks().iter().rev().take_while(|block| block.hash != fork.hash);
            self.blocks.extend(left.map(|block| (block.hash, true, seen)));
        }
        // One that was never the tip at a look came by the last one.
        let found = path.iter().skip(1).map(|block| block.hash);
        let known = |hash| self.tips.iter().find(|(tip, _)| *tip == hash).map_or(seen, |(_, seen)| *seen);
        if path.is_empty() {
            self.blocks.push((tip, false, seen));
        } else {
            self.blocks.extend(found.map(|hash| (hash, false, known(hash))));
        }
        self.tips.drain(..self.tips.len() - 1);
    }

    /// A payment entered the queue, from a block taken back or not.
    pub fn came(&mut self, back: bool) {
        self.came.push(back);
    }

    /// A payment left the queue, which held it at `rate`.
    pub fn left(&mut self, entry: &TxEntry, rate: FeeRate, reason: TxRemoval) {
        let Some(Open { changes, .. }) = &mut self.open else { return };
        let table = match reason {
            TxRemoval::Mined => &mut changes.mined,
            TxRemoval::Replaced { .. } => &mut changes.replaced,
            TxRemoval::Vanished => &mut changes.gone,
        };
        table.add(Key::left(entry.first_seen, rate, self.now), entry.into());
    }

    /// The look is over, `graph` drawn from what the store then holds.
    pub fn looked(&mut self, txs: &TxStore, graph: &Snapshot, complete: bool) {
        let first = txs.len() - self.came.len();
        let came = self.came.drain(..).enumerate();
        if let Some(Open { changes, unseen, .. }) = &mut self.open {
            for (index, back) in came {
                let entry = &txs.record_at(first + index).entry;
                let table = if back { &mut changes.came_back } else { &mut changes.arrived };
                table.add(Key::waiting(entry.first_seen, graph.txs()[first + index].chunk_rate), entry.into());
            }
            if complete && let Some(last) = self.looked {
                *unseen += Some(self.now.saturating_sub(*last)).filter(|&away| away > LATE).unwrap_or(0);
            }
        }
        if complete {
            self.looked = Some(self.now);
        }
    }

    /// Adds the row of the minute that just ended, if one did. `served`: what readers see.
    pub fn record(&mut self, state: &State, graph: &Snapshot, served: &Snapshot, client: &Client) {
        if self.place.is_none() || served.ensure_projection().is_err() {
            return;
        }
        let now = Timestamp::now();
        if let Some(minute) = self.due(now) {
            let node = || (client.get_node_release().ok(), client.get_max_mempool().ok());
            self.write(now, minute, queue(state, graph), served.into(), self.heights(client), node);
        }
    }

    /// The minute that just ended, when its row is still to write.
    fn due(&mut self, now: Timestamp) -> Option<u32> {
        let minute = *now / 60;
        if minute + 1 < self.last {
            // The clock was set back: what follows goes in another file.
            self.open = None;
        } else if minute <= self.last {
            return None;
        }
        self.last = minute;
        self.now = now;
        // Once it is too late for a minute, the next row covers it.
        (*now % 60 <= LATE && self.is_fresh()).then_some(minute)
    }

    fn write(
        &mut self,
        now: Timestamp,
        minute: u32,
        queue: Table,
        answers: Answers,
        blocks: Vec<SeenBlock>,
        node: impl Fn() -> (Option<String>, Option<u64>),
    ) {
        match self.try_write(now, minute, queue, answers, blocks, node) {
            Ok(()) => {
                self.failing = false;
                self.blocks.clear();
            }
            Err(error) => {
                if !self.failing {
                    let dir = self.place.as_ref().map(|place| place.dir.display().to_string()).unwrap_or_default();
                    warn!(%error, "The record of the queue in {dir} has a gap: tried again each minute, in a new file");
                }
                self.failing = true;
                self.open = None;
            }
        }
    }

    /// The blocks since the last row, their heights asked of the node.
    fn heights(&self, client: &Client) -> Vec<SeenBlock> {
        let seen = self.blocks.iter().map(|&(hash, taken_back, at)| {
            let height = client.get_block_header_info(&hash).ok().map(|header| Height::from(header.height as u64));
            SeenBlock { hash, height, taken_back, at }
        });
        seen.collect()
    }

    fn try_write(
        &mut self,
        now: Timestamp,
        minute: u32,
        queue: Table,
        answers: Answers,
        mut blocks: Vec<SeenBlock>,
        node: impl Fn() -> (Option<String>, Option<u64>),
    ) -> Result<()> {
        let Place { dir, observer, bitview, exit } = self.place.as_ref().expect("a place to write");
        let day = minute / MINUTES_A_DAY;
        let late = *now - minute * 60;
        // Deleted meanwhile, as people may: what follows goes in another file.
        self.open.take_if(|open| !open.path.exists());
        if let Some(open) = &mut self.open {
            let mut changes = std::mem::take(&mut open.changes);
            let mut moved = queue.clone();
            moved.merge(&open.queue, -1);
            for (table, sign) in changes.signed() {
                moved.merge(table, -sign);
            }
            debug_assert!(moved.is_even(), "a payment came or left uncounted");
            changes.moved = moved;
            let row = Row {
                minute,
                late,
                unseen: std::mem::take(&mut open.unseen),
                changes: Some(changes),
                whole: minute.is_multiple_of(60).then(|| queue.clone()),
                answers: answers.clone(),
                blocks: std::mem::take(&mut blocks),
            };
            let row = row.encode(hourly_from(open.day));
            let _guard = exit.lock();
            open.file.write_all(&row)?;
            // Said once, even if the next file then can't be made.
            self.blocks.clear();
            if open.day == day {
                open.queue = queue;
                return Ok(());
            }
        }

        let hourly_from = hourly_from(day);
        let (node, max_mempool) = node();
        let start = Start {
            format: VERSION,
            observer: observer.clone(),
            bitview: bitview.clone(),
            chain: chain().network.to_core_arg().into(),
            node,
            max_mempool,
            hourly_from: Timestamp::from(hourly_from * 3_600),
        };
        let row = Row { minute, late, unseen: 0, changes: None, whole: Some(queue.clone()), answers, blocks };
        let mut bytes = start.encode();
        bytes.extend(row.encode(hourly_from));
        let path = dir.join(now.to_iso8601().replace(':', ""));
        let _guard = exit.lock();
        fs::create_dir_all(dir)?;
        let mut file = File::create_new(&path)?;
        if let Err(error) = file.write_all(&bytes) {
            let _ = fs::remove_file(&path);
            return Err(error.into());
        }
        info!("The queue is recorded each minute in {}", path.display());
        self.open = Some(Open { path, file, day, queue, changes: Changes::default(), unseen: 0 });
        Ok(())
    }
}

/// The first hour a file of `day` counts by itself.
fn hourly_from(day: u32) -> u32 {
    day.saturating_sub(HOURLY_DAYS) * 24
}

/// Every payment waiting, by the hour it came in and its level now.
fn queue(state: &State, graph: &Snapshot) -> Table {
    let mut queue = Table::default();
    for ((_, record), tx) in state.txs.records().zip(graph.txs()) {
        debug_assert_eq!(record.entry.txid, tx.txid);
        queue.add(Key::waiting(record.entry.first_seen, tx.chunk_rate), (&record.entry).into());
    }
    debug_assert_eq!(queue.total().count as usize, state.info.count);
    queue
}
