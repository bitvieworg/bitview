use std::{ops::Deref, sync::Arc};

use bitview_api::{HeightOrDate, TimePeriod, UtxoChanges, UtxoOrigins, UtxoSet, UtxoSetDiff};
use bitview_primitives::{Bitcoin, Date, Height, Index, Sats};
use bytes::Bytes;
use serde_json::to_writer;
use statedb::{Amount, BlockDiff, Reader, State, View};

use super::{ResolvedPoint, json, mining::start_height};
use crate::{Error, OptionData, Query, Result};

fn btc(sats: u64) -> Bitcoin {
    Bitcoin::from(Sats::new(sats))
}

fn append_changes(body: &mut Vec<u8>, rows: &[(u32, u64, u64)]) {
    body.extend_from_slice(b"{\"height\":");
    json::append_array(body, rows, |out, row| json::int(out, 0, u64::from(row.0)));
    json::key(body, "count");
    json::append_array(body, rows, |out, row| json::int(out, 0, row.1));
    json::key(body, "supply");
    json::append_array(body, rows, |out, row| json::decimal::<8>(out, 0, row.2));
    body.push(b'}');
}

/// The sum of `values`, one per block, over each period: from its first block, in `starts`, to the
/// next one's.
fn sum_periods<T: Copy + Into<u64>>(values: &[T], starts: &[Height]) -> Vec<u64> {
    let starts = || starts.iter().map(|&start| usize::from(start));
    starts()
        .zip(starts().skip(1).chain([values.len()]))
        .map(|(start, end)| values[start..end].iter().map(|&value| value.into()).sum())
        .collect()
}

const CHUNK: usize = 64;

/// Amounts summed by creation height, in chunks of heights that are each made at the first one
/// added. A day's blocks spend coins of tens of thousands of heights, most of them close
/// together: this is faster than a hash map and a sort.
struct ByHeight {
    /// By height / `CHUNK`: the chunk's place in `chunks`, plus one. 0: none yet.
    places: Vec<u32>,
    chunks: Vec<[Amount; CHUNK]>,
}

impl ByHeight {
    /// For heights through `last`.
    fn new(last: usize) -> Self {
        let places = vec![0; last / CHUNK + 1];
        Self { chunks: Vec::with_capacity(places.len()), places }
    }

    /// An error for a height past the table: only a damaged journal has one.
    fn add(&mut self, height: u32, amount: Amount) -> Result<()> {
        let height = height as usize;
        let place = (self.places.get_mut(height / CHUNK))
            .ok_or(Error::Internal("a coin spent before it was created"))?;
        if *place == 0 {
            self.chunks.push([Amount::default(); CHUNK]);
            *place = self.chunks.len() as u32;
        }
        let sum = &mut self.chunks[*place as usize - 1][height % CHUNK];
        *sum = *sum + amount;
        Ok(())
    }

    /// Height, count and sats of each height added, ascending.
    fn rows(&self) -> Vec<(u32, u64, u64)> {
        let mut rows = Vec::new();
        for (at, &place) in self.places.iter().enumerate().filter(|(_, place)| **place > 0) {
            let sums = &self.chunks[place as usize - 1];
            rows.extend(
                (at * CHUNK..)
                    .zip(sums)
                    .filter(|(_, sum)| sum.count > 0)
                    .map(|(height, sum)| (height as u32, sum.count, sum.sats)),
            );
        }
        rows
    }
}

/// The blocks a request about the UTXO set names, and the set's history opened under their pin, which
/// its bodies read: no file is opened twice.
pub struct UtxoSetPoint {
    point: ResolvedPoint,
    view: View,
    pub(super) date: Date,
}

impl Deref for UtxoSetPoint {
    type Target = ResolvedPoint;

    fn deref(&self) -> &ResolvedPoint {
        &self.point
    }
}

impl UtxoSetPoint {
    /// A reader of the point's history through the blocks its pin publishes: the point lies
    /// within them.
    fn reader(&self) -> Result<Reader<'_>> {
        Ok(self.view.reader(usize::from(self.pin.lengths().height))?)
    }

    /// The set after block `last`.
    pub(super) fn state(&self) -> Result<Arc<State>> {
        // At the tip, borrows the published state rather than cloning it.
        let state = self.reader()?.state_shared_at(usize::from(self.last) + 1)?;
        if state.hash() != *self.hash {
            return Err(Error::updating());
        }
        Ok(state)
    }

    /// The set after block `last`, as the JSON of `UtxoSet`: its origins by creation height, or
    /// summed by the period of `index` (one `Index::is_period` holds for) that height is in.
    pub fn set_json(&self, q: &Query, index: Option<Index>) -> Result<Bytes> {
        let state = self.state()?;
        let (counts, sats, total) = (state.counts(), state.sats(), state.total());
        let Some(index) = index else {
            return self.set_body(total, None, counts, sats);
        };
        let starts = q.period_starts(index, self.last);
        let dates = (0..starts.len()).map(|row| index.index_to_date(row)).collect::<Option<Vec<_>>>();
        self.set_body(total, dates, &sum_periods(counts, &starts), &sum_periods(sats, &starts))
    }

    /// `dates` name the rows of `counts` and `sats`, where a row is a day or longer.
    fn set_body<C: Copy + Into<u64>>(
        &self,
        total: Amount,
        dates: Option<Vec<Date>>,
        counts: &[C],
        sats: &[u64],
    ) -> Result<Bytes> {
        let mut body = Vec::with_capacity(256 + 16 * sats.len() + 13 * dates.as_ref().map_or(0, Vec::len));
        json::open(&mut body, self.last, &self.hash, &self.date)?;
        json::key(&mut body, "count");
        json::append(&mut body, total.count, json::int);
        json::key(&mut body, "supply");
        json::append(&mut body, total.sats, json::decimal::<8>);
        body.extend_from_slice(b",\"origins\":{");
        if let Some(dates) = &dates {
            body.extend_from_slice(b"\"date\":");
            to_writer(&mut body, dates)?;
            body.push(b',');
        }
        body.extend_from_slice(b"\"count\":");
        json::append_array(&mut body, counts, |out, &count| {
            json::int(out, 0, count.into())
        });
        json::key(&mut body, "supply");
        json::append_array(&mut body, sats, |out, &sats| {
            json::decimal::<8>(out, 0, sats)
        });
        body.extend_from_slice(b"}}");
        debug_assert!(
            body == serde_json::to_vec(&UtxoSet {
                height: self.last,
                hash: self.hash,
                date: self.date,
                count: total.count,
                supply: btc(total.sats),
                origins: UtxoOrigins {
                    date: dates,
                    count: counts.iter().map(|&count| count.into()).collect(),
                    supply: sats.iter().map(|&sats| btc(sats)).collect(),
                },
            })?,
            "the UTXO set body is its schema's JSON"
        );
        Ok(Bytes::from(body))
    }

    /// What each block from `first` through `last` changed, in order, read from their journals.
    pub(super) fn each_diff(&self, mut each: impl FnMut(usize, BlockDiff<'_>) -> Result<()>) -> Result<()> {
        let (first, last) = (usize::from(self.first), usize::from(self.last));
        // (Up to `last`: a reader reads 128 blocks ahead where it can.)
        let reader = self.view.reader(last + 1)?;
        let mut diffs = reader.diffs(first)?;
        for height in first..=last {
            each(height, diffs.advance()?.data()?)?;
        }
        if diffs.hash() != Some(*self.hash) {
            return Err(Error::updating());
        }
        Ok(())
    }

    /// What blocks `first` through `last` changed, read from their journals alone, as the JSON
    /// of `UtxoSetDiff`.
    pub fn diff_json(&self) -> Result<Bytes> {
        let (first, last) = (usize::from(self.first), usize::from(self.last));
        let mut created: Vec<(u32, u64, u64)> = Vec::with_capacity(last - first + 1);
        let mut spent = ByHeight::new(last);
        self.each_diff(|height, diff| {
            created.push((height as u32, diff.created.count, diff.created.sats));
            for (origin, amount) in diff.removed() {
                spent.add(origin, amount)?;
            }
            Ok(())
        })?;
        let spent = spent.rows();

        let mut body = Vec::with_capacity(256 + (created.len() + spent.len()) * 24);
        body.extend_from_slice(b"{\"first\":");
        json::append(&mut body, u64::from(self.first), json::int);
        json::key(&mut body, "last");
        json::append(&mut body, u64::from(self.last), json::int);
        json::field(&mut body, "hash", &self.hash)?;
        json::field(&mut body, "date", &self.date)?;
        json::key(&mut body, "created");
        append_changes(&mut body, &created);
        json::key(&mut body, "spent");
        append_changes(&mut body, &spent);
        body.push(b'}');

        debug_assert!(
            body == serde_json::to_vec(&UtxoSetDiff {
                first: self.first,
                last: self.last,
                hash: self.hash,
                date: self.date,
                created: UtxoChanges {
                    height: created.iter().map(|row| Height::from(row.0)).collect(),
                    count: created.iter().map(|row| row.1).collect(),
                    supply: created.iter().map(|row| btc(row.2)).collect(),
                },
                spent: UtxoChanges {
                    height: spent.iter().map(|row| Height::from(row.0)).collect(),
                    count: spent.iter().map(|row| row.1).collect(),
                    supply: spent.iter().map(|row| btc(row.2)).collect(),
                },
            })?,
            "the UTXO set diff body is its schema's JSON"
        );
        Ok(Bytes::from(body))
    }
}

impl Query {
    /// `point` among the blocks both the UTXO set's history and the chain publish.
    pub fn utxo_set_point(&self, point: Option<HeightOrDate>) -> Result<UtxoSetPoint> {
        let pin = self.pin_safe_lengths()?;
        let view = self.plugins().utxo_set.view()?;
        let end = view.len_within(usize::from(pin.lengths().height));
        let point = self.resolve_point_below(end, point, pin)?;
        Ok(UtxoSetPoint { date: self.block_date(point.last)?, point, view })
    }

    /// The blocks of the past 24 hours, as the `_24h` series have them.
    pub(super) fn utxo_set_past_day(&self) -> Result<UtxoSetPoint> {
        let mut past = self.utxo_set_point(None)?;
        past.point.first = start_height(self, TimePeriod::Day, past.last)?;
        Ok(past)
    }

    /// The first block of each period of `index` through block `last`'s, as the series at `index`
    /// have them: an empty period starts where the next one does.
    fn period_starts(&self, index: Index, last: Height) -> Vec<Height> {
        let mut starts = self.plugins().mappings.first_heights(index);
        starts.truncate(starts.partition_point(|&start| start <= last));
        starts
    }
}
