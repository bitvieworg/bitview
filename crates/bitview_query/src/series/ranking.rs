//! A series' highest or lowest rows, and where a row stands among all.

use bitview_api::{RankedRow, RankingOrder, SeriesRanking, SeriesRankingQuery};
use bitview_primitives::{Accumulation, Height, Index, SeriesName, Timestamp, Txid};
use bitview_traversable::Blocks;
use serde_json::from_slice;
use vecdb::{BoundedVec, ReadableVec, VecIndex, i64_to_usize};

use super::{ResolvedQuery, row_key};
use crate::{Error, OptionData, Query, Result, check_bound, pin::block_span};

/// The rows one call reads through: every block until about 2036, and never the 1.5 billion transactions.
const MAX_ROWS: usize = 1_500_000;
/// The rows held at once, whatever the series' length.
const ROWS_READ: usize = 1 << 16;

/// A row and its value, turned so that the first in the order asked is the highest; NaN for none.
#[derive(Clone, Copy)]
struct Scored {
    row: usize,
    score: f64,
}

impl Query {
    /// The first rows of `resolved`'s one series in the order asked, and the rank of the one `at`. Without a `start`, the
    /// rows before the first value other than 0 are left out, as what didn't exist yet was counted 0. So is a last row
    /// whose period isn't over, where its value is of all of the period's blocks. A running total has no ranking.
    pub fn ranking(
        &self,
        resolved: &ResolvedQuery,
        name: &SeriesName,
        asked: &SeriesRankingQuery,
    ) -> Result<SeriesRanking> {
        let (read, index) = (&resolved.read, resolved.index);
        let info = self.resolve_series_info(name).ok_or_else(|| self.missing_series_error(name))?;
        if self.registry().accumulation(name.as_str()) == Some(Accumulation::Cumulative) {
            return Err(Error::InvalidParam(format!(
                "`{name}` is a running total since the start of the chain, and most only grow, so their highest rows are \
                 their latest: where there is a series of what it adds up, or of its sum over a window, rank that"
            )));
        }
        let column = read.columns().next().expect("one series was selected");
        let total = read.rows()?;
        let last = total.checked_sub(1).zip(read.tip_height());
        let unfinished = last.and_then(|(row, tip)| self.unfinished_row(index, row, tip));
        let end = resolved.end.min(info.whole_rows(index, total, unfinished.as_ref()));
        let start = resolved.start.min(end);
        if end - start > MAX_ROWS {
            return Err(Error::LimitExceeded(
                format!(
                    "`{name}` has {} rows by `{index}` in this range, over the {MAX_ROWS} one call ranks: narrow it with \
                     `start` and `end`, or use a coarser index, such as `height`",
                    end - start
                )
                .into(),
            ));
        }

        let sign = if asked.order == RankingOrder::Highest { 1.0 } else { -1.0 };
        // (Counted from the last row ranked, a negative one is as settled as the range is.)
        let at = (asked.at.map(|at| {
            let row = i64_to_usize(self.range_index_to_i64(at, index, read.pin())?.0, end);
            check_bound(read.pin(), row, total)?;
            let value = numbers(&column, row, total.min(row + 1), name)?.first().copied();
            Ok::<_, Error>(Scored { row, score: sign * value.unwrap_or(f64::NAN) })
        }))
        .transpose()?;

        let (mut ranked, mut before_at, mut first_row) = (0, 0, None);
        let mut first: Vec<Scored> = Vec::new();
        for from in (start..end).step_by(ROWS_READ) {
            self.check_deadline()?;
            let to = end.min(from + ROWS_READ);
            // What a row has to beat to be listed: known once the list is full.
            let least = first.get(*asked.limit - 1).map_or(f64::NEG_INFINITY, |scored| scored.score);
            for (row, value) in (from..to).zip(numbers(&column, from, to, name)?) {
                if !value.is_finite() || (value == 0.0 && first_row.is_none() && asked.start.is_none()) {
                    continue;
                }
                first_row.get_or_insert(row);
                ranked += 1;
                let score = sign * value;
                before_at += usize::from(at.is_some_and(|at| score > at.score));
                if first.len() < *asked.limit || score > least {
                    first.push(Scored { row, score });
                }
            }
            first.sort_unstable_by(|a, b| b.score.total_cmp(&a.score).then(a.row.cmp(&b.row)));
            first.truncate(*asked.limit);
        }
        if let Some((asked, at)) = asked.at.zip(at)
            && !(at.score.is_finite() && first_row.is_some_and(|first| (first..end).contains(&at.row)))
        {
            return Err(Error::NotFound(format!(
                "`at={asked}` isn't one of the rows ranked: those with a value, from `start`, or else the first other than \
                 0, up to `end` and to the last whose period is over"
            )));
        }

        let of_txs = self.of_txs(resolved, name, &column);
        let ranked_row = |Scored { row, score }, rank| -> Result<RankedRow> {
            self.check_deadline()?;
            let time = self.row_times(index, row, row + 1).and_then(|times| times.into_iter().next().flatten());
            let mut value = Vec::new();
            column.write_json_value_at(row, &mut value)?;
            let txid = if index == Index::TxIndex {
                Some(self.indexer().vecs().transactions.txid.collect_one_at(row).data()?)
            } else if let Some((txs, id)) = &of_txs {
                self.tx_with(resolved, txs, id, row, sign * score)?
            } else {
                None
            };
            Ok(RankedRow {
                rank,
                row: row_key(index, row),
                time: time.map(Timestamp::to_iso8601),
                value: from_slice(&value)?,
                txid,
            })
        };
        let mut rows = Vec::with_capacity(first.len());
        let mut rank = 0;
        for (place, scored) in first.iter().enumerate() {
            if place == 0 || scored.score < first[place - 1].score {
                rank = place + 1;
            }
            rows.push(ranked_row(*scored, rank)?);
        }
        Ok(SeriesRanking {
            series: name.clone(),
            index,
            order: asked.order,
            unit: info.row_unit(index),
            ranked,
            rows,
            at: at.map(|at| ranked_row(at, before_at + 1)).transpose()?,
            unfinished: unfinished.filter(|_| start < end && end == total && info.blocks() != Blocks::First),
            note: first_row
                .zip(resolved.as_of)
                .and_then(|(first, height)| self.price_note(std::slice::from_ref(name), index, first, height)),
        })
    }

    /// Of a series that is each block's highest or lowest of what its transactions have, `{id}_max` or `{id}_min` as every
    /// such series is named: the values by transaction, and their id.
    fn of_txs<'a>(
        &self,
        resolved: &'a ResolvedQuery,
        name: &SeriesName,
        column: &BoundedVec<'_>,
    ) -> Option<(BoundedVec<'a>, SeriesName)> {
        if resolved.index != Index::Height {
            return None;
        }
        let name = self.canonical_series(name).unwrap_or(name.as_str());
        let id = SeriesName::from(name.strip_suffix("_max").or_else(|| name.strip_suffix("_min"))?);
        let txs = resolved.read.column(&self.get_entry(&id, Index::TxIndex).ok()?);
        (txs.value_type_name() == column.value_type_name()).then_some((txs, id))
    }

    /// The first transaction of block `row` whose value is `value`, its coinbase only if no other has it: sizes count
    /// the coinbase, fees don't, and are 0 in a block without another. None when no transaction has the value: an estimate,
    /// or that 0.
    fn tx_with(
        &self,
        resolved: &ResolvedQuery,
        txs: &BoundedVec<'_>,
        id: &SeriesName,
        row: usize,
        value: f64,
    ) -> Result<Option<Txid>> {
        let lengths = resolved.read.pin().lengths();
        let vecs = &self.indexer().vecs().transactions;
        let span = block_span(&vecs.first_tx_index, Height::from(row), lengths, lengths.tx_index.to_usize())?;
        let values = numbers(txs, span.start, span.end, id)?;
        let Some(place) = (1..values.len()).chain((value != 0.0).then_some(0)).find(|&place| values.get(place) == Some(&value)) else {
            return Ok(None);
        };
        Ok(Some(vecs.txid.collect_one_at(span.start + place).data()?))
    }
}

/// Rows `from..to` as numbers, all of them.
pub(super) fn numbers(column: &BoundedVec<'_>, from: usize, to: usize, name: &SeriesName) -> Result<Vec<f64>> {
    let values = column.read_f64(from, to)?.ok_or_else(|| {
        Error::InvalidParam(format!("`{name}` holds {} values, not numbers: they have no order", column.value_type_name()))
    })?;
    // A rollback is rewriting the rows it hides.
    if values.len() < to - from {
        return Err(Error::updating());
    }
    Ok(values)
}
