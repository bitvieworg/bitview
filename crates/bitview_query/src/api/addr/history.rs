//! An address's payments, each with its time, its change and the balance after it.

use std::{cmp::Reverse, collections::BTreeMap, ops::Range};

use bitview_api::{AddressHistory, Format, HistoryOrder, RangeIndex, UnfinishedRows};
use bitview_mempool::PublishedTx;
use bitview_primitives::{Address, AddressBytes, Cents, Height, OutputType, Sats, Timestamp, TxIndex, Txid, TypeIndex};
use bitview_vecs::priced_range;
use rustc_hash::FxHashMap;
use serde_json::{Value, to_writer};
use vecdb::{ReadMode, ReadableVec, VecIndex};

use super::{changes::sats, parse_addr};
use crate::{
    Error, OptionData, Query, ReadPin, Result,
    block_span, read_sorted,
    series::{grouped, write_cell},
};

/// Rows an answer holds at most, beside those of payments not in a block yet.
pub const ADDRESS_HISTORY_ROWS: usize = 100;

/// Transactions read for one answer at most: its rows, and those between them and the nearer end of the history, where
/// the balance is known. What a cold disk gives in the time an answer has.
const READ: usize = 200;

/// Payments not in a block yet that an answer holds. They are never paged, as a block takes them in another order than they
/// came: a page that ended among them would lose or repeat some once one arrives. An address with more is shown without.
/// (Nor may an assistant's page end among them: these and the rows in blocks fit one, 29 of its 36 KB at their widest.)
const WAITING: usize = 100;

/// A refusal counts the transactions up to here.
const COUNTED: usize = 10_000;

const COLUMNS: [(&str, &str); 7] = [
    ("time", "The block's time, UTC, as its miner wrote it. null: not in a block yet."),
    ("height", "The block's height. null: not in a block yet."),
    ("txid", "The transaction."),
    (
        "change_sat",
        "Satoshis: what the transaction paid the address less what it spent from it, the fee included. null: not in a block \
         yet, and what it spends is still being looked up.",
    ),
    (
        "balance_sat",
        "Satoshis the address held after this row: the balance_sat of the row above less that row's change_sat. null: \
         not known this far from both ends of the history, or a change up to here isn't known yet; never zero.",
    ),
    ("price_usd_estimate", "US dollars per bitcoin at that block, Bitview's own estimate."),
    ("change_usd_estimate", "US dollars: change_sat at that estimated price."),
];

/// What `balance_sat` says of itself with the oldest first.
const BALANCE_OLDEST_FIRST: &str = "Satoshis the address held after this row: the balance_sat of the row above plus this \
                                    row's change_sat. null: not known this far from both ends of the history, or a change \
                                    up to here isn't known yet; never zero.";

/// What [`Query::addr_history`] is asked for.
pub struct AddrHistoryRange {
    /// The first block, and the one after the last.
    pub start: Option<RangeIndex>,
    pub end: Option<RangeIndex>,
    /// Which end of it the first page holds, and which way the pages go on.
    pub order: HistoryOrder,
    /// Only what follows this one of the address's transactions in a block, in that order.
    pub after_txid: Option<Txid>,
    /// Of the rows in blocks. Without it, everything asked for has to fit.
    pub limit: Option<usize>,
}

/// A page of an address's history.
pub struct AddrHistory {
    pub bytes: Vec<u8>,
    /// How many payments not in a block yet it leaves out, for a CSV has no place to say so.
    pub waiting_left_out: usize,
    /// Whether no block changes it, short of a deep reorg.
    pub settled: bool,
    /// The last block it covers: the published tip, but a settled answer's own, as it stays in caches while the tip goes
    /// on. `None` when it covers no block.
    pub height: Option<Height>,
}

/// One row, before its cells.
struct Row {
    txid: Txid,
    /// `None` while what it spends isn't known.
    change: Option<i64>,
    /// `None` while it isn't in a block.
    block: Option<Block>,
}

#[derive(Clone, Copy)]
struct Block {
    height: Height,
    time: Timestamp,
    /// `None` before the first price.
    price: Option<Cents>,
}

impl Query {
    /// The transactions of `addr` in `range`, in its order, those waiting in the mempool newer than the chain's, as one
    /// publication holds them.
    pub fn addr_history(&self, addr: Address, range: AddrHistoryRange, format: Format) -> Result<AddrHistory> {
        let is_oldest_first = range.order == HistoryOrder::Oldest;
        let further = if is_oldest_first { "newer" } else { "older" };
        if let Some(limit) = range.limit
            && limit > ADDRESS_HISTORY_ROWS
        {
            return Err(Error::LimitExceeded(
                format!(
                    "limit={limit} is over the {ADDRESS_HISTORY_ROWS} rows of one answer: ask with \
                     limit={ADDRESS_HISTORY_ROWS}, then for the {further} rows with after_txid, the last row's txid"
                )
                .into(),
            ));
        }
        let limit = range.limit.unwrap_or(ADDRESS_HISTORY_ROWS);
        let bytes = parse_addr(&addr)?;
        let mempool = self.mempool();
        let (stats, pin) = self.addr_chain(&bytes, ReadMode::Blocking)?;
        let pin = &pin;
        let found = stats.type_index.map(|number| (OutputType::from(&bytes), number));
        let tip = Self::tip_height(pin)?;
        let published = pin.lengths();

        // What is asked for, as a run of the chain's transactions.
        let [(start, start_settled), (end, end_settled)] = self.height_range(range.start, range.end, pin)?;
        let first_txs = &self.indexer().vecs().transactions.first_tx_index;
        let first_tx = |height: usize| {
            block_span(first_txs, Height::from(height), published, published.tx_index.to_usize())
                .map(|span| TxIndex::from(span.start))
        };
        let mut asked = first_tx(start)?..first_tx(end)?;
        let cursor = match &range.after_txid {
            Some(txid) => match self.confirmed_cursor(txid, pin)? {
                Some(tx) if self.txs_of(found, tx..tx.incremented(), pin)?.next().transpose()?.is_some() => Some(tx),
                _ => {
                    return Err(match self.pending_view(mempool.as_deref(), pin)? {
                        // One a reorg left in limbo is unknown for the moment only.
                        Some((_, view)) if view.in_limbo(txid) => Error::updating(),
                        Some((mempool, view)) if mempool.addr_has_tx(&bytes, txid, &view)? => Error::WaitingAfterTxid,
                        _ => Error::UnknownAfterTxid,
                    });
                }
            },
            None => None,
        };
        // The last block it can lie in, and whether the answer up to there stays so.
        let mut last = end.checked_sub(1).map(Height::from);
        let mut top_settled = end_settled && last.is_none_or(|block| published.is_settled(block));
        match cursor {
            Some(tx) if is_oldest_first => asked.start = asked.start.max(tx.incremented()),
            Some(tx) if tx < asked.end => {
                asked.end = tx;
                let block = self.confirmed_status_height_bounded(tx, published)?;
                (last, top_settled) = (Some(block), published.is_settled(block));
            }
            _ => {}
        }
        asked.start = asked.start.min(asked.end);

        // The page's transactions in the chain, oldest first, and the one that would follow them.
        let mut history = self.txs_of(found, asked.clone(), pin)?;
        let mut page = Vec::with_capacity(limit);
        let next = loop {
            let tx = if is_oldest_first { history.next() } else { history.next_back() };
            match tx.transpose()? {
                Some(tx) if page.len() < limit => page.push(tx),
                next => break next,
            }
        };
        if !is_oldest_first {
            page.reverse();
        }
        let more = next.is_some();
        if more && range.limit.is_none() {
            let left = history.take(COUNTED).count();
            // (The page, and the one that didn't fit.)
            let count = page.len() + 1 + left;
            let more_than = if left == COUNTED { "more than " } else { "" };
            return Err(Error::LimitExceeded(
                format!(
                    "What you ask for holds {more_than}{} transactions in blocks, and one answer \
                     {ADDRESS_HISTORY_ROWS}: ask with limit={ADDRESS_HISTORY_ROWS}, then for the {further} rows with after_txid, \
                     the last row's txid, or for fewer blocks with start and end",
                    grouped(count)
                )
                .into(),
            ));
        }

        // The waiting ones are the newest: on the page that holds the newest of all, unless what is asked for ends before
        // them.
        let holds_newest = if is_oldest_first { !more } else { cursor.is_none() };
        if range.end.is_some() && holds_newest && end == published.height.to_usize() {
            // An `end` past the last block read is brought back to it: blocks still to be read may hold more.
            self.check_caught_up(pin)?;
        }
        let asks_waiting = range.end.is_none() && holds_newest;
        let (mut rows, left_out) =
            if asks_waiting { self.waiting_rows(&bytes, mempool.as_deref(), pin)? } else { (Vec::new(), 0) };
        let unfinished = rows.len();

        // The balance is known at both ends of the history: today's, and none before the first. The page's is counted
        // from the first of them within reach, beginning with the end the pages come from.
        let held = match next {
            Some(next) if is_oldest_first => asked.start..next,
            Some(next) => next.incremented()..asked.end,
            None => asked,
        };
        let reach = READ - page.len();
        let mut sides = [(true, held.end..published.tx_index), (false, TxIndex::ZERO..held.start)];
        if is_oldest_first {
            sides.reverse();
        }
        let mut beside = None;
        for (is_today, side) in sides {
            if beside.is_none() {
                beside = self.within(found, side, reach, pin)?.map(|txs| (is_today, txs));
            }
        }
        let is_from_today = beside.as_ref().is_some_and(|&(is_today, _)| is_today);
        let txids = &self.indexer().vecs().transactions.txid;
        let sorted = page.iter().map(|tx| tx.to_usize()).collect::<Vec<_>>();
        txids.prefetch_all_at(&sorted);
        let mut read = page.clone();
        read.extend(beside.iter().flat_map(|(_, txs)| txs));
        read.sort_unstable();
        let changes = match found {
            Some(address) => self.addr_changes(address, &read, published)?,
            None => Vec::new(),
        };
        let change_of = |tx: &TxIndex| changes[read.binary_search(tx).expect("a page's transaction was read")];
        let sum = |txs: &[TxIndex]| txs.iter().map(change_of).sum::<i64>();
        // Before the page's oldest row.
        let opening = beside.map(|(_, beside)| {
            if is_from_today {
                sats(stats.balance) - sum(&beside) - sum(&page)
            } else {
                sum(&beside)
            }
        });

        let blocks = self.blocks_of(&sorted, pin)?.into_iter().rev();
        let page_txids = read_sorted(txids, &sorted)?.into_iter().rev();
        rows.extend(page.iter().rev().zip(page_txids).zip(blocks).map(|((tx, txid), block)| Row {
            txid,
            change: Some(change_of(tx)),
            block: Some(block),
        }));
        let mut balances = balances(&rows, opening);
        let closing = balances.first().copied().unwrap_or(opening);
        let mut in_blocks = rows.iter().filter_map(|row| row.block);
        let newest = in_blocks.next();
        let oldest = in_blocks.next_back().or(newest);
        if is_oldest_first {
            rows.reverse();
            balances.reverse();
        }

        let bytes = match format {
            Format::CSV => csv(&rows, &balances)?,
            Format::JSON => {
                let price_words = oldest
                    .zip(newest)
                    .and_then(|(oldest, newest)| crate::series::price_words(Some(oldest.height), newest.height, newest.time))
                    .map(|words| format!("price_usd_estimate, change_usd_estimate: {words}"));
                let waiting_words = (left_out > 0).then(|| {
                    format!(
                        "The {} payments not in a block yet are left out: an answer holds {WAITING} of them at most.",
                        grouped(left_out)
                    )
                });
                let notes = waiting_words.into_iter().chain(price_words).collect::<Vec<_>>();
                let mut unit =
                    COLUMNS.map(|(name, unit)| (name.to_owned(), unit.to_owned())).into_iter().collect::<BTreeMap<_, _>>();
                if is_oldest_first {
                    unit.insert("balance_sat".to_owned(), BALANCE_OLDEST_FIRST.to_owned());
                }
                let answer = AddressHistory {
                    address: addr,
                    opening_sat: opening,
                    closing_sat: closing,
                    more,
                    columns: COLUMNS.map(|(name, _)| name.to_owned()).to_vec(),
                    rows: cells(&rows, &balances).map(Vec::from).collect(),
                    unit,
                    unfinished: (unfinished > 0)
                        .then(|| {
                            let until = self.plugins().mappings.timestamp.monotonic.collect_one(tip).data()?;
                            Ok::<_, Error>(UnfinishedRows { rows: unfinished, until: until.to_iso8601(), height: tip })
                        })
                        .transpose()?,
                    waiting_left_out: left_out,
                    note: (!notes.is_empty()).then(|| notes.join(" ")),
                };
                let mut out = Vec::with_capacity(rows.len() * 220 + 2048);
                to_writer(&mut out, &answer)?;
                out
            }
        };
        // A full page from the oldest on ends with its last row, and is full for as long as the next one stays.
        if is_oldest_first && let Some(next) = next {
            last = newest.map(|block| block.height);
            top_settled = published.is_settled(self.confirmed_status_height_bounded(next, published)?);
        }
        // (Counted from today's balance, it turns null once enough payments came after it.)
        let settled = start_settled && top_settled && !asks_waiting && !is_from_today;
        Ok(AddrHistory {
            bytes,
            waiting_left_out: left_out,
            settled,
            height: if settled { last } else { Some(tip) },
        })
    }

    /// The transactions of the address `found` in `range`, oldest first; none for one never paid.
    fn txs_of(
        &self,
        found: Option<(OutputType, TypeIndex)>,
        range: Range<TxIndex>,
        pin: &ReadPin,
    ) -> Result<impl DoubleEndedIterator<Item = bitview_error::Result<TxIndex>>> {
        Ok(found
            .filter(|_| !range.is_empty())
            .map(|(kind, number)| self.addr_tx_history(kind, number, range, pin))
            .transpose()?
            .into_iter()
            .flatten())
    }

    /// Those in `range`; `None` when there are more than `reach`.
    fn within(
        &self,
        found: Option<(OutputType, TypeIndex)>,
        range: Range<TxIndex>,
        reach: usize,
        pin: &ReadPin,
    ) -> Result<Option<Vec<TxIndex>>> {
        // (From the newest: the index holds the latest in memory.)
        let run = self.txs_of(found, range, pin)?.rev().take(reach + 1).collect::<bitview_error::Result<Vec<_>>>()?;
        Ok((run.len() <= reach).then_some(run))
    }

    /// The block of each of `txs`, transactions oldest first.
    fn blocks_of(&self, txs: &[usize], pin: &ReadPin) -> Result<Vec<Block>> {
        let tx_heights = self.plugins().mappings.tx_heights.load();
        let mut tx_heights = tx_heights.cursor();
        let heights = txs
            .iter()
            .map(|&tx| Ok(tx_heights.get(TxIndex::from(tx)).data()?.to_usize()))
            .collect::<Result<Vec<_>>>()?;
        if heights.last().is_some_and(|&last| last >= pin.lengths().height.to_usize()) {
            return Err(Error::updating());
        }
        let times = read_sorted(&self.indexer().vecs().blocks.timestamp, &heights)?;
        let unpriced = heights.partition_point(|&height| priced_range(height..height + 1).is_empty());
        let prices = read_sorted(&self.plugins().price.spot.cents.height, &heights[unpriced..])?;
        Ok((heights.into_iter().zip(times).enumerate())
            .map(|(at, (height, time))| Block {
                height: Height::from(height),
                time,
                price: at.checked_sub(unpriced).map(|at| prices[at]),
            })
            .collect())
    }
}

impl Query {
    /// The rows of the address's waiting transactions, newest first; none when there are more than [`WAITING`], and how many
    /// are then left out. `StateUpdating` while there is a mempool with no view ([`Self::pending_view`]): what waits can't
    /// be told then, which isn't that nothing does.
    fn waiting_rows(
        &self,
        addr: &AddressBytes,
        mempool: Option<&bitview_mempool::ReadOnlyState>,
        pin: &ReadPin,
    ) -> Result<(Vec<Row>, usize)> {
        let Some(mempool) = mempool else {
            return Ok((Vec::new(), 0));
        };
        let Some((mempool, view)) = self.pending_view(Some(mempool), pin)? else {
            return Err(Error::updating());
        };
        let mut txs = mempool.addr_txs(addr, None, WAITING + 1, &view)?;
        if txs.len() > WAITING {
            return Ok((Vec::new(), mempool.addr_stats(addr, &view)?.tx_count as usize));
        }
        children_first(&mut txs);
        let rows = txs.iter().map(|tx| Row { txid: tx.tx.txid, change: waiting_change(tx, addr), block: None });
        Ok((rows.collect(), 0))
    }
}

/// The mempool dates a transaction to the second and orders those of one second by txid: here one that spends another of
/// them stands above it, or the balance between the two would be under 0.
fn children_first(txs: &mut [PublishedTx]) {
    for second in txs.chunk_by_mut(|a, b| a.first_seen == b.first_seen).filter(|second| second.len() > 1) {
        let at = second.iter().enumerate().map(|(at, tx)| (tx.tx.txid, at)).collect::<FxHashMap<_, _>>();
        let spends = second
            .iter()
            .enumerate()
            .flat_map(|(child, tx)| tx.tx.input.iter().filter_map(|input| at.get(&input.txid)).map(move |&parent| (child, parent)))
            .collect::<Vec<_>>();
        let mut depths = vec![0; second.len()];
        while spends.iter().fold(false, |moved, &(child, parent)| {
            let is_low = depths[child] <= depths[parent];
            if is_low {
                depths[child] = depths[parent] + 1;
            }
            moved | is_low
        }) {}
        second.sort_by_key(|tx| Reverse(depths[at[&tx.tx.txid]]));
    }
}

/// What a waiting transaction pays `addr` less what it spends from it, once all it spends is known.
fn waiting_change(tx: &PublishedTx, addr: &AddressBytes) -> Option<i64> {
    let of_addr = |output: &bitview_primitives::TxOut| {
        if output.addr_bytes().as_ref() == Some(addr) { sats(output.value) } else { 0 }
    };
    let paid = tx.tx.output.iter().map(of_addr).sum::<i64>();
    let spent = tx.tx.input.iter().map(|input| input.prevout.as_ref().map(of_addr)).sum::<Option<i64>>()?;
    Some(paid - spent)
}

/// What the address holds after each of `rows`, from what it held before the last, the oldest: unknown from a row whose
/// change is.
fn balances(rows: &[Row], opening: Option<i64>) -> Vec<Option<i64>> {
    let mut balance = opening;
    let mut balances = rows
        .iter()
        .rev()
        .map(|row| {
            balance = balance.zip(row.change).map(|(balance, change)| balance + change);
            balance
        })
        .collect::<Vec<_>>();
    balances.reverse();
    balances
}

/// Each row's cells, in the order of [`COLUMNS`].
fn cells(rows: &[Row], balances: &[Option<i64>]) -> impl Iterator<Item = [Value; COLUMNS.len()]> {
    rows.iter().zip(balances).map(|(row, &balance)| {
        let price = row.block.and_then(|block| block.price).map(u64::from);
        // (Zero added: a dust payment out isn't -0.)
        let dollars = |cents: f64| Value::from(cents.round() / 100.0 + 0.0);
        [
            row.block.map(|block| block.time.to_iso8601()).into(),
            row.block.map(|block| block.height.to_usize()).into(),
            row.txid.to_string().into(),
            row.change.into(),
            balance.into(),
            price.map(|price| dollars(price as f64)).into(),
            price
                .zip(row.change)
                .map(|(price, change)| dollars(change as f64 * price as f64 / f64::from(Sats::ONE_BTC)))
                .into(),
        ]
    })
}

/// The columns and rows alone.
fn csv(rows: &[Row], balances: &[Option<i64>]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity((rows.len() + 1) * 160);
    out.extend_from_slice(COLUMNS.map(|(name, _)| name).join(",").as_bytes());
    out.push(b'\n');
    for row in cells(rows, balances) {
        for (at, cell) in row.iter().enumerate() {
            if at > 0 {
                out.push(b',');
            }
            write_cell(&mut out, cell, Format::CSV)?;
        }
        out.push(b'\n');
    }
    Ok(out)
}
