use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::{Date, Day1};
use bitview_api::{TimePeriod, UtxoChanges, UtxoOrigins, UtxoSet, UtxoSetDiff};
use bitview_primitives::{Bitcoin, BlockHash, Height, Index, Sats};
use bytes::Bytes;
use statedb::{Amount, BlockDiff, Reader, View};

use super::{json, mining::start_height};
use crate::{Error, OptionData, Query, ReadPin, Result, check_bound};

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

/// The published blocks a point covers: one block, or a UTC day's blocks. It keeps the pin it was
/// resolved under and the history opened under it, which its bodies read: the tag and the body
/// come from one publication, and no file is opened twice.
pub struct UtxoSetPoint {
    pub(super) pin: SafeLengths,
    view: View,
    pub(super) first: Height,
    pub(super) last: Height,
    hash: BlockHash,
    pub(super) date: Date,
    settled: bool,
}

impl UtxoSetPoint {
    /// The last covered block's hash.
    pub fn hash(&self) -> &BlockHash {
        &self.hash
    }

    /// Whether the URL pins the point below the reorg window: appends never change it.
    pub fn is_settled(&self) -> bool {
        self.settled
    }

    /// A reader of the point's history through the blocks its pin publishes: the point lies
    /// within them.
    fn reader(&self) -> Result<Reader<'_>> {
        Ok(self.view.reader(usize::from(self.pin.lengths().height))?)
    }

    /// The set after block `last`, as the JSON of `UtxoSet`: its origins by creation height, or
    /// summed by the period of `index` (one `Index::is_period` holds for) that height is in.
    pub fn set_json(&self, q: &Query, index: Option<Index>) -> Result<Bytes> {
        // At the tip, borrows the published state rather than cloning it.
        let state = self.reader()?.state_shared_at(usize::from(self.last) + 1)?;
        if state.hash() != *self.hash {
            return Err(Error::updating());
        }
        let (counts, sats, total) = (state.counts(), state.sats(), state.total());
        let Some(index) = index else {
            return self.set_body(total, counts, sats);
        };
        let starts = q.period_starts(index, self.last);
        self.set_body(total, &sum_periods(counts, &starts), &sum_periods(sats, &starts))
    }

    fn set_body<C: Copy + Into<u64>>(&self, total: Amount, counts: &[C], sats: &[u64]) -> Result<Bytes> {
        let mut body = Vec::with_capacity(256 + 16 * sats.len());
        json::open(&mut body, self.last, &self.hash, &self.date)?;
        json::key(&mut body, "count");
        json::append(&mut body, total.count, json::int);
        json::key(&mut body, "supply");
        json::append(&mut body, total.sats, json::decimal::<8>);
        body.extend_from_slice(b",\"origins\":{\"count\":");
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
    pub fn utxo_set_point_latest(&self) -> Result<UtxoSetPoint> {
        let (pin, view, last) = self.utxo_set_tip()?;
        self.utxo_set_point(pin, view, last, last, false)
    }

    /// The blocks of the past 24 hours, as the `_24h` series have them.
    pub(super) fn utxo_set_point_past_day(&self) -> Result<UtxoSetPoint> {
        let (pin, view, last) = self.utxo_set_tip()?;
        let first = start_height(self, TimePeriod::Day, last)?;
        self.utxo_set_point(pin, view, first, last, false)
    }

    fn utxo_set_tip(&self) -> Result<(ReadPin, View, Height)> {
        let pin = self.pin_safe_lengths()?;
        let (view, end) = self.utxo_set_view(&pin)?;
        if end == 0 {
            return Err(Error::NotFound("No published UTXO set".into()));
        }
        Ok((pin, view, Height::from(end - 1)))
    }

    pub fn utxo_set_point_height(&self, height: Height) -> Result<UtxoSetPoint> {
        let pin = self.pin_safe_lengths()?;
        check_bound(&pin, height, pin.lengths().height)?;
        let (view, end) = self.utxo_set_view(&pin)?;
        if usize::from(height) >= end {
            return Err(Error::NotFound(format!("Block {height} is not published")));
        }
        let settled = pin.lengths().is_settled(height);
        self.utxo_set_point(pin, view, height, height, settled)
    }

    pub fn utxo_set_point_date(&self, date: Date) -> Result<UtxoSetPoint> {
        let pin = self.pin_safe_lengths()?;
        let (view, end) = self.utxo_set_view(&pin)?;
        let day = Day1::try_from(date)?;
        let (heights, settled) = self.day_heights(day, end, &pin)?;
        self.utxo_set_point(
            pin,
            view,
            Height::from(heights.start),
            Height::from(heights.end - 1),
            settled,
        )
    }

    /// The first block of each period of `index` through block `last`'s, as the series at `index`
    /// have them: an empty period starts where the next one does.
    fn period_starts(&self, index: Index, last: Height) -> Vec<Height> {
        let mut starts = self.plugins().mappings.first_heights(index);
        starts.truncate(starts.partition_point(|&start| start <= last));
        starts
    }

    /// The UTXO set's history, opened once for a request, and the blocks both it and the chain
    /// publish under `pin`.
    fn utxo_set_view(&self, pin: &ReadPin) -> Result<(View, usize)> {
        let view = self.plugins().utxo_set.view()?;
        let end = view.len_within(usize::from(pin.lengths().height));
        Ok((view, end))
    }

    fn utxo_set_point(
        &self,
        pin: ReadPin,
        view: View,
        first: Height,
        last: Height,
        settled: bool,
    ) -> Result<UtxoSetPoint> {
        let (hash, date) = self.block_hash_and_date(last)?;
        Ok(UtxoSetPoint {
            pin: pin.into_inner(),
            view,
            first,
            last,
            hash,
            date,
            settled,
        })
    }
}
