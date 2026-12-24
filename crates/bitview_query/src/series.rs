use std::{cmp::Ordering, fmt::Write, mem, ops::Range};

use bitview_catalog::TreeNode;
use bitview_primitives::{
    BlockHashPrefix, Date, DifficultyEpoch, HalvingEpoch, INDEX_EPOCH, Index, SeriesName, TxInIndex,
    TxOutIndex,
};
use bitview_api::{
    DetailedSeriesCount, Format, PaginatedSeries, RangeIndex, SearchQuery, SeriesInfo, SeriesList,
    SeriesListQuery, SeriesSelection,
};
use bitview_primitives::{Height, Timestamp, TxIndex, Version};
use itoa::Buffer;
use jiff::civil::Date as CivilDate;
use vecdb::{BoundedVec, ReadableVec, ValueWriter, i64_to_usize};

use crate::{
    Error, Query, Result, SeriesNotFound, check_bound,
    error::{Instead, truncate_series_name},
};
use bitview_plugin_indexer::SafeLengths;

mod compute;
mod latest;
mod read;
mod registry;
#[cfg(feature = "full-api")]
mod last_time;
#[cfg(feature = "full-api")]
mod ranking;
#[cfg(feature = "full-api")]
mod sentence;
mod table;

pub use compute::Formula;
pub use read::SeriesRead;
pub use registry::{Answer, FormerIs, FormerSeries, ResolvedSeriesInfo, SeriesEntry, SeriesRegistry, SharedSeries};
#[cfg(feature = "full-api")]
pub use sentence::{Figure, grouped, is_plain};
#[cfg(feature = "full-api")]
pub(crate) use sentence::price_words;
pub(crate) use registry::SeriesEntryLookup;
pub use table::{row_key, row_key_name, row_key_weight};
#[cfg(feature = "full-api")]
pub(crate) use table::write_cell;

// Buffer-capacity estimates, in bytes.
const CSV_HEADER_BYTES_PER_COL: usize = 10;
const CSV_CELL_BYTES: usize = 15;
const JSON_CELL_BYTES: usize = 20;

/// `Bulk` with the JSON of the items that aren't columns, each by its place in the array, in order.
enum JsonShape<'a> {
    Single,
    Bulk(&'a [(usize, Vec<u8>)]),
    Raw,
}

/// How much a range may weigh, in bytes.
#[derive(Clone, Copy)]
pub struct WeightLimit {
    pub max: usize,
    /// What a row weighs beside its series' values.
    pub beside_values: usize,
}

impl From<usize> for WeightLimit {
    /// `max` for the values alone.
    fn from(max: usize) -> Self {
        Self { max, beside_values: 0 }
    }
}

impl Query {
    /// Write one series response without materializing an intermediate value tree.
    /// `total` is omitted so historical-range bodies remain cacheable across appends.
    fn write_series_data(
        vec: &BoundedVec<'_>,
        index: Index,
        start: usize,
        end: usize,
        buf: &mut Vec<u8>,
    ) -> Result<()> {
        debug_assert!(start <= end && end <= vec.visible_len());
        let mut integer = Buffer::new();

        buf.extend_from_slice(b"{\"version\":");
        buf.extend_from_slice(integer.format(u32::from(vec.version())).as_bytes());
        buf.extend_from_slice(b",\"index\":\"");
        buf.extend_from_slice(index.name().as_bytes());
        buf.extend_from_slice(b"\",\"type\":\"");
        buf.extend_from_slice(vec.value_type_name().as_bytes());
        buf.extend_from_slice(b"\",\"start\":");
        buf.extend_from_slice(integer.format(start).as_bytes());
        buf.extend_from_slice(b",\"end\":");
        buf.extend_from_slice(integer.format(end).as_bytes());
        buf.extend_from_slice(b",\"data\":");
        vec.write_json(Some(start), Some(end), buf)?;
        buf.push(b'}');

        Ok(())
    }

    /// The series that are what was asked, or the closest when none is: only `/search/latest` can say which.
    pub fn search_series(&self, query: &SearchQuery) -> Vec<&'static str> {
        let found = self.registry().search_fitting(&query.q, *query.limit);
        found.series.into_iter().map(|answer| answer.id).collect()
    }

    /// The error for a name no series has: what became of it, else today's id of a former one, or
    /// else the three its words find. Read from the registry alone, so it needs no pin and waits behind no read.
    pub fn missing_series_error(&self, series: &SeriesName) -> Error {
        self.missing_series(series, &mut true)
    }

    /// `may_search` is taken by the one search for nearest names.
    fn missing_series(&self, series: &SeriesName, may_search: &mut bool) -> Error {
        let registry = self.registry();
        let series = series.to_string();
        if let Some(answer) = registry.retired(&series) {
            return Error::SeriesRetired { series, answer };
        }
        let instead = match registry.changed(&series) {
            Some((now, change)) => Instead::Changed { now, change: change.clone() },
            None if mem::take(may_search) => {
                let found = registry.search(&series.replace('_', " "), 3).series;
                Instead::Nearest(found.into_iter().map(|answer| answer.id).collect())
            }
            None => Instead::Nearest(Vec::new()),
        };
        Error::SeriesNotFound(SeriesNotFound::new(series, instead))
    }

    /// The columns under the names they were asked by (an alias names its column, as the id it
    /// stands for did).
    fn columns_to_csv(
        columns: &[BoundedVec<'_>],
        names: &[SeriesName],
        start: usize,
        end: usize,
    ) -> Result<Vec<u8>> {
        let num_cols = columns.len();
        let mut csv = Vec::with_capacity(num_cols * CSV_HEADER_BYTES_PER_COL);
        for (i, name) in names.iter().enumerate() {
            if i > 0 {
                csv.push(b',');
            }
            csv.extend_from_slice(name.as_bytes());
        }
        csv.push(b'\n');

        if start == end {
            return Ok(csv);
        }

        // Stream a single column without materializing Vec<T>.
        if num_cols == 1 {
            columns[0].write_csv_column(Some(start), Some(end), &mut csv)?;
            return Ok(csv);
        }

        let from = Some(start as i64);
        let to = Some(end as i64);
        let num_rows = end - start;
        csv.reserve(num_rows * num_cols * CSV_CELL_BYTES);
        // One scope for every cell: each writer's own scope joins it instead of registering.
        let _scope = columns[0].bounds().enter();

        let mut writers: Vec<_> = columns
            .iter()
            .map(|col| col.create_writer(from, to))
            .collect();

        for _ in 0..num_rows {
            for (i, writer) in writers.iter_mut().enumerate() {
                if i > 0 {
                    csv.push(b',');
                }
                writer.write_next(&mut csv)?;
            }
            csv.push(b'\n');
        }

        Ok(csv)
    }

    /// Those of `series` that can't be read by `index`, each by its place and why: a name no series has, or an index it
    /// isn't served at. Nearest names are searched for the first unknown one alone, as a request can name dozens. Read from
    /// the registry alone, with no pin: a route calls it before it waits at a gate.
    pub fn refused_series(&self, series: &[SeriesName], index: Index) -> Vec<(usize, Error)> {
        let mut may_search = true;
        (series.iter().enumerate())
            .filter_map(|(place, series)| match self.find_entry(series, index) {
                Ok(Some(_)) => None,
                Ok(None) => Some((place, self.missing_series(series, &mut may_search))),
                Err(error) => Some((place, error)),
            })
            .collect()
    }

    fn get_entry(&self, series: &SeriesName, index: Index) -> Result<SeriesEntry<'static>> {
        self.find_entry(series, index)?
            .ok_or_else(|| self.missing_series_error(series))
    }

    fn find_entry(
        &self,
        series: &SeriesName,
        index: Index,
    ) -> Result<Option<SeriesEntry<'static>>> {
        match self.registry().lookup_entry(series, index) {
            SeriesEntryLookup::Found(entry) => Ok(Some(entry)),
            SeriesEntryLookup::Unsupported(indexes) => {
                let answer = self.registry().retired(series).map_or_else(
                    || {
                        let supported = indexes
                            .iter()
                            .map(|index| format!("/api/series/{series}/{}", index.name()))
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("doesn't support the requested index. Try: {supported}")
                    },
                    str::to_owned,
                );
                Err(Error::SeriesUnsupportedIndex {
                    series: truncate_series_name(series.to_string()),
                    answer,
                })
            }
            SeriesEntryLookup::Missing => Ok(None),
        }
    }

    /// Latest value, written as range responses write their values.
    /// With it, the block it is as of: the published tip it was read at.
    pub fn latest_json(&self, series: &SeriesName, index: Index) -> Result<(Vec<u8>, Option<Height>)> {
        let entry = self.get_entry(series, index)?;
        let read = SeriesRead::new(self, vec![entry])?;
        let rows = read.rows()?;
        let vec = read.columns().next().unwrap();
        let mut value = Vec::new();
        if let Some(last) = rows.checked_sub(1) {
            vec.write_json_value_at(last, &mut value)?;
        }
        if value.is_empty() {
            return Err(Error::NoData);
        }
        Ok((value, read.tip_height()))
    }

    pub fn len(&self, series: &SeriesName, index: Index) -> Result<usize> {
        let entry = self.get_entry(series, index)?;
        SeriesRead::new(self, vec![entry])?.rows()
    }

    /// Metadata lookup without missing-name suggestions. Unsupported indexes
    /// retain their normal error; only an unknown name returns `None`.
    pub fn find_version(&self, series: &SeriesName, index: Index) -> Result<Option<Version>> {
        Ok(self
            .find_entry(series, index)?
            .map(|entry| entry.version()))
    }

    fn search_entries(&self, params: &SeriesSelection) -> Result<Vec<SeriesEntry<'static>>> {
        if params.series.is_empty() {
            return Err(Error::NoSeries);
        }
        params
            .series
            .iter()
            .map(|series| self.get_entry(series, params.index))
            .collect()
    }

    fn weight(read: &SeriesRead, from: Option<i64>, to: Option<i64>) -> usize {
        read.columns()
            .map(|v| v.range_weight(from, to))
            .fold(0, usize::saturating_add)
    }

    /// Resolve query metadata without formatting (cheap), so callers can
    /// decide whether the representation body is needed before formatting.
    pub fn resolve(&self, params: SeriesSelection, limit: WeightLimit) -> Result<ResolvedQuery> {
        let read = SeriesRead::new(self, self.search_entries(&params)?)?;
        let index = params.index;

        let total = read.rows()?;
        let version = read.columns().map(|vec| vec.version()).sum::<Version>();

        let resolve_bound =
            |ri: RangeIndex| -> Result<(i64, bool)> { self.range_index_to_i64(ri, index, read.pin()) };
        // A bound the URL pins whatever the chain's length: not counted from the end, nor past
        // the rows (a date after the last block included), nor decided by a block a reorg can
        // replace.
        let pinned = |(bound, settled): (i64, bool)| {
            settled && usize::try_from(bound).is_ok_and(|bound| bound <= total)
        };

        let (start, start_pinned) = match params.start {
            Some(ri) => {
                if let RangeIndex::Int(row) = ri {
                    check_start(index, row, total)?;
                }
                let (start, settled) = resolve_bound(ri)?;
                // A start past a lowered publication targets rows being rewritten, not missing;
                // ends and limits are caps, so they clamp.
                if let Ok(start) = usize::try_from(start) {
                    check_bound(read.pin(), start, total)?;
                }
                (i64_to_usize(start, total), pinned((start, settled)))
            }
            None => (0, true),
        };

        let (end, end_pinned) = match params.end {
            Some(ri) => {
                if let RangeIndex::Int(row) = ri {
                    check_end(index, row)?;
                }
                let (end, settled) = resolve_bound(ri)?;
                (i64_to_usize(end, total), pinned((end, settled)))
            }
            None => (total, false),
        };
        // `end` and `limit` both cap the range: the tighter one wins.
        let (end, end_pinned) = match params.limit {
            Some(limit) => {
                let capped = start.saturating_add(*limit);
                let by_limit = (capped.min(total), start_pinned && capped <= total);
                match by_limit.0.cmp(&end) {
                    Ordering::Less => by_limit,
                    Ordering::Equal => (end, end_pinned || by_limit.1),
                    Ordering::Greater => (end, end_pinned),
                }
            }
            None => (end, end_pinned),
        };

        let end = end.max(start);
        let weight = Self::weight(&read, Some(start as i64), Some(end as i64))
            .saturating_add((end - start) * limit.beside_values);
        if weight > limit.max {
            // A row weighs the same wherever it is, so the rows that fit are a share of those asked.
            let max_rows = limit.max / (weight / (end - start));
            return Err(Error::WeightExceeded {
                requested: weight,
                max: limit.max,
                max_rows,
                next: start + max_rows,
            });
        }

        let anchor = if start_pinned && end_pinned {
            self.series_anchor(&read, index, end, total)
        } else {
            read.tip_anchor()
        };
        let as_of = self.as_of(&read, index, start, end, total);

        Ok(ResolvedQuery {
            read,
            series: params.series,
            format: params.format,
            index,
            version,
            start,
            end,
            anchor,
            as_of,
        })
    }

    /// What rows `..end` of a range its URL pins are tied to. Rows wholly below the first height
    /// a reorg of `SETTLED_DEPTH` blocks replaces are historical: anchored to the last block they
    /// depend on, which appends never change and any deeper reorg replacing those rows does.
    /// Anything else, and any series rewriting existing rows, is tied to the published tip, as is
    /// a range the chain's length or a replaceable block decides (see [`Query::resolve`]).
    fn series_anchor(
        &self,
        read: &SeriesRead,
        index: Index,
        end: usize,
        total: usize,
    ) -> SeriesAnchor {
        let pin = read.pin();
        let tip = read.tip_anchor();
        let Some(cutoff) = pin.lengths().reorg_cutoff() else {
            return tip;
        };
        if read.is_mutable() || end > self.first_row_at(index, cutoff).unwrap_or(0).min(total) {
            return tip;
        }
        let height = if index.is_date_based() {
            // A period's extent depends on the block after it: the next period's first block ends
            // it (by its monotonic timestamp), empty periods included.
            match self
                .plugins()
                .series_mappings
                .and_then(|mappings| mappings.first_height_at(index, end))
            {
                Some(height) if height < cutoff => Some(height),
                _ => return tip,
            }
        } else {
            end.checked_sub(1)
                .and_then(|row| self.last_height_through(index, row, cutoff))
        };
        let hash = height
            .and_then(|height| self.indexer().vecs().blocks.blockhash.collect_one(height))
            .unwrap_or_default();
        SeriesAnchor::Historical(BlockHashPrefix::from(&hash))
    }

    /// The last block rows `start..end` hold data of: none for no rows; the published tip for rows
    /// reaching it, or rewritten as the chain grows; else the last block of row `end - 1`.
    fn as_of(&self, read: &SeriesRead, index: Index, start: usize, end: usize, total: usize) -> Option<Height> {
        let tip = read.tip_height()?;
        if start == end {
            None
        } else if end >= total || read.is_mutable() {
            Some(tip)
        } else {
            self.last_height_through(index, end - 1, tip.incremented())
        }
    }

    /// The row of `index` holding block `height`: its period, or its first entity.
    fn first_row_at(&self, index: Index, height: Height) -> Option<usize> {
        let v = self.indexer().vecs();
        let row = match index {
            Index::Height => usize::from(height),
            Index::DifficultyEpoch => usize::from(DifficultyEpoch::from(height)),
            Index::HalvingEpoch => usize::from(HalvingEpoch::from(height)),
            _ if index.is_date_based() => index.timestamp_to_index(
                self.plugins()
                    .series_mappings?
                    .timestamp
                    .monotonic
                    .collect_one(height)?,
            )?,
            Index::TxIndex => v.transactions.first_tx_index.collect_one(height)?.into(),
            Index::TxInIndex => v.inputs.first_txin_index.collect_one(height)?.into(),
            Index::TxOutIndex => v.outputs.first_txout_index.collect_one(height)?.into(),
            Index::EmptyScriptOutputIndex => v
                .scripts
                .empty_script
                .first_index
                .collect_one(height)?
                .into(),
            Index::OpReturnOutputIndex => v.op_return.first_index.collect_one(height)?.into(),
            Index::P2MSOutputIndex => v.scripts.p2ms.first_index.collect_one(height)?.into(),
            Index::UnknownScriptOutputIndex => v
                .scripts
                .unknown_script
                .first_index
                .collect_one(height)?
                .into(),
            Index::P2AAddressIndex => v.addrs.p2a.first_index.collect_one(height)?.into(),
            Index::P2PK33AddressIndex => v.addrs.p2pk33.first_index.collect_one(height)?.into(),
            Index::P2PK65AddressIndex => v.addrs.p2pk65.first_index.collect_one(height)?.into(),
            Index::P2PKHAddressIndex => v.addrs.p2pkh.first_index.collect_one(height)?.into(),
            Index::P2SHAddressIndex => v.addrs.p2sh.first_index.collect_one(height)?.into(),
            Index::P2TRAddressIndex => v.addrs.p2tr.first_index.collect_one(height)?.into(),
            Index::P2WPKHAddressIndex => v.addrs.p2wpkh.first_index.collect_one(height)?.into(),
            Index::P2WSHAddressIndex => v.addrs.p2wsh.first_index.collect_one(height)?.into(),
            _ => unreachable!("{index:?} is neither block-mapped nor an entity"),
        };
        Some(row)
    }

    /// For a height, epoch, halving or entity index: the last block whose rows reach no further
    /// than `row`, a row below `cutoff`'s first one; `None` when the rows through `row` hold no
    /// block.
    fn last_height_through(&self, index: Index, row: usize, cutoff: Height) -> Option<Height> {
        match (index, self.plugins().series_mappings) {
            (Index::Height, _) => Some(Height::from(row)),
            // Periods: the block before the next one's first (a date's by monotonic timestamp).
            (_, Some(mappings))
                if index.is_date_based() || matches!(index, Index::DifficultyEpoch | Index::HalvingEpoch) =>
            {
                mappings.first_height_at(index, row + 1)?.decremented()
            }
            // Every block has transactions, inputs and outputs: the block holding `row`.
            (Index::TxIndex, Some(mappings)) => mappings.tx_heights.get(TxIndex::from(row)),
            (Index::TxInIndex, Some(mappings)) => mappings.input_heights.get(TxInIndex::from(row)),
            (Index::TxOutIndex, Some(mappings)) => mappings.output_heights.get(TxOutIndex::from(row)),
            // Other entities, and epochs and transactions without the mappings plugin: the block
            // before the first one below the cutoff starting past `row`.
            _ => {
                let (mut low, mut high) = (0, usize::from(cutoff));
                while low < high {
                    let middle = low + (high - low) / 2;
                    if self.first_row_at(index, Height::from(middle))? <= row {
                        low = middle + 1;
                    } else {
                        high = middle;
                    }
                }
                Height::from(low).decremented()
            }
        }
    }

    #[inline]
    pub fn format(&self, resolved: ResolvedQuery) -> Result<Vec<u8>> {
        Self::format_as(resolved, JsonShape::Single)
    }

    /// Like `format`, but JSON is an array even for one series, with each of `others`, JSON too, at its place in it (in
    /// order). CSV is unchanged.
    #[inline]
    pub fn format_bulk(&self, resolved: ResolvedQuery, others: &[(usize, Vec<u8>)]) -> Result<Vec<u8>> {
        Self::format_as(resolved, JsonShape::Bulk(others))
    }

    /// Raw JSON values without the SeriesData wrapper. CSV is unchanged.
    pub fn format_raw(&self, resolved: ResolvedQuery) -> Result<Vec<u8>> {
        Self::format_as(resolved, JsonShape::Raw)
    }

    fn format_as(resolved: ResolvedQuery, shape: JsonShape<'_>) -> Result<Vec<u8>> {
        let ResolvedQuery {
            read,
            series,
            format,
            index,
            start,
            end,
            ..
        } = resolved;
        let vecs = read.columns().collect::<Vec<_>>();
        if matches!(format, Format::CSV) {
            return Self::columns_to_csv(&vecs, &series, start, end);
        }

        let raw = matches!(shape, JsonShape::Raw);
        let array = vecs.len() > 1 || matches!(shape, JsonShape::Bulk(_));
        let wrappers = if raw { 2 } else { 256 };
        let cells = (end - start) * vecs.len();
        let mut json = Vec::with_capacity(cells * JSON_CELL_BYTES + wrappers);
        let mut items = vecs.iter().map(Ok).collect::<Vec<_>>();
        if let JsonShape::Bulk(others) = shape {
            for (place, other) in others {
                items.insert(*place, Err(other));
            }
        }
        if array {
            json.push(b'[');
        }
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 {
                json.push(b',');
            }
            match item {
                Err(other) => json.extend_from_slice(other),
                Ok(vec) if raw => vec.write_json(Some(start), Some(end), &mut json)?,
                Ok(vec) => Self::write_series_data(vec, index, start, end, &mut json)?,
            }
        }
        if array {
            json.push(b']');
        }
        Ok(json)
    }

    pub fn series_count(&self) -> DetailedSeriesCount {
        self.registry().series_count()
    }

    pub fn indexes(&self) -> &'static [Index] {
        self.registry().indexes()
    }

    pub fn series_list(&self, query: &SeriesListQuery) -> PaginatedSeries {
        self.registry().series_page(query)
    }

    /// The catalog as served: each series at its place, and each alias at its released place too.
    pub fn series_catalog(&self) -> TreeNode {
        let registry = self.registry();
        registry.catalog().with_aliases(registry.alias_places()).0
    }

    /// The id of the series an alias answers as; `None` for any other name.
    pub fn canonical_series(&self, alias: &str) -> Option<&'static str> {
        self.registry().canonical(alias)
    }

    /// The series a former id is today, with other numbers, where it is served at `index`; `None` for any other name.
    pub fn changed_series(&self, former: &str, index: Index) -> Option<&'static str> {
        let &(now, _) = self.registry().changed(former)?;
        matches!(self.find_entry(&now.into(), index), Ok(Some(_))).then_some(now)
    }

    pub fn series_info(&self, series: &SeriesName) -> Option<SeriesInfo> {
        self.registry().series_info(series)
    }

    pub fn resolve_series_info(&self, series: &SeriesName) -> Option<ResolvedSeriesInfo<'static>> {
        self.registry().resolve_series_info(series)
    }

    /// The blocks from `start` up to, not including, `end`, by the rules of a series at `height`, each with whether no
    /// later block moves it.
    #[cfg(feature = "full-api")]
    pub(crate) fn height_range(
        &self,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        pin: &SafeLengths,
    ) -> Result<[(usize, bool); 2]> {
        let total = usize::from(pin.lengths().height);
        if let Some(RangeIndex::Int(start)) = start {
            check_start(Index::Height, start, total)?;
        }
        if let Some(RangeIndex::Int(end)) = end {
            check_end(Index::Height, end)?;
        }
        let block = |bound: Option<RangeIndex>, unset: (usize, bool)| match bound {
            None => Ok(unset),
            Some(bound) => {
                let (height, settled) = self.range_index_to_i64(bound, Index::Height, pin)?;
                let is_pinned = settled && usize::try_from(height).is_ok_and(|height| height <= total);
                Ok::<_, Error>((i64_to_usize(height, total), is_pinned))
            }
        };
        Ok([block(start, (0, true))?, block(end, (total, false))?])
    }

    /// A bound as a row, and whether it is settled: a date or timestamp a block decides only once
    /// that block lies below the reorg window.
    fn range_index_to_i64(
        &self,
        ri: RangeIndex,
        index: Index,
        pin: &SafeLengths,
    ) -> Result<(i64, bool)> {
        match ri {
            RangeIndex::Int(i) => Ok((i, true)),
            RangeIndex::Date(date) => self.date_to_i64(date, index, pin),
            RangeIndex::Timestamp(instant) => {
                // A calendar bucket holds the instant's second; a block stamped in whole seconds is
                // before it only if stamped before its next whole second.
                let second = Timestamp::new(instant.as_second() as u32);
                let block_bound = if instant.subsec_nanosecond() == 0 {
                    second
                } else {
                    Timestamp::new(second.saturating_add(1))
                };
                self.timestamp_to_i64(second, block_bound, index, pin)
            }
        }
    }

    fn date_to_i64(&self, date: Date, index: Index, pin: &SafeLengths) -> Result<(i64, bool)> {
        let calendar = date.try_into_jiff()?;
        if let Some(idx) = index.date_to_index(date) {
            return Ok((idx as i64, true));
        }
        let days = CivilDate::constant(1970, 1, 1).until(calendar)?.get_days();
        // A date before 1970 lies before every index's first row, like 1970 itself.
        let seconds = u32::try_from((i64::from(days) * 86_400).max(0))
            .map_err(|_| Error::InvalidParam(format!("date out of timestamp range: {date}")))?;
        let ts = Timestamp::new(seconds);
        self.timestamp_to_i64(ts, ts, index, pin)
    }

    /// `ts` in a calendar index; `block_bound` (`ts` rounded up to a whole second) for a block's.
    fn timestamp_to_i64(
        &self,
        ts: Timestamp,
        block_bound: Timestamp,
        index: Index,
        pin: &SafeLengths,
    ) -> Result<(i64, bool)> {
        if let Some(idx) = index.timestamp_to_index(ts) {
            return Ok((idx as i64, true));
        }
        let to_index: fn(Height) -> usize = match index {
            Index::Height => usize::from,
            Index::DifficultyEpoch => |height| usize::from(DifficultyEpoch::from(height)),
            Index::HalvingEpoch => |height| usize::from(HalvingEpoch::from(height)),
            // Before the index's first period: its first row, as a height bound before genesis.
            _ if index.is_date_based()
                && index.index_to_timestamp(0).is_some_and(|first| ts < first) =>
            {
                return Ok((0, true));
            }
            _ if index.is_date_based() => {
                return Err(Error::InvalidParam(format!(
                    "date/timestamp out of range for index '{index}'"
                )));
            }
            _ => {
                return Err(Error::InvalidParam(format!(
                    "date/timestamp ranges not supported for index '{index}'"
                )));
            }
        };
        // Past the last block: the selected series' exclusive end.
        Ok(match self.height_for_timestamp(block_bound, pin)? {
            Some(height) => {
                let height = Height::from(height);
                (
                    to_index(height) as i64,
                    pin.lengths().is_settled(height),
                )
            }
            None => (i64::MAX, false),
        })
    }

    /// The first block height at or after a given timestamp, `None` past the last block.
    /// Search the guarded published vector; no copied cross-query timestamp map.
    fn height_for_timestamp(&self, ts: Timestamp, pin: &SafeLengths) -> Result<Option<usize>> {
        // The indexer's own block timestamps aren't monotonic, so only mappings' can be searched.
        let Some(mappings) = self.plugins().series_mappings else {
            return Err(Error::InvalidParam(
                "date and timestamp ranges need the mappings plugin, which this server leaves out".into(),
            ));
        };
        let timestamps = &mappings.timestamp.monotonic;
        let len = usize::from(pin.lengths().height);
        let mut position = 0;
        let mut end = len;
        while position < end {
            let middle = position + (end - position) / 2;
            if timestamps.collect_one_at(middle).ok_or(Error::NoData)? < ts {
                position = middle + 1;
            } else {
                end = middle;
            }
        }
        Ok((position < len).then_some(position))
    }
}

/// Whether no row of `index` comes near 20 million for centuries, so that a number that high is no
/// position anyone holds: block and time indexes, not those of transactions and what they carry.
fn rows_stay_low(index: Index) -> bool {
    index.is_date_based()
        || matches!(index, Index::Height | Index::DifficultyEpoch | Index::HalvingEpoch)
}

fn past_any_row(name: &str, row: i64, index: Index) -> Error {
    Error::InvalidParam(format!(
        "{name}={row} is a row number, past any row of {index}: write a date as YYYY-MM-DD, or a \
         time as YYYY-MM-DDTHH:MM:SSZ"
    ))
}

/// Refuses a `start` that is a date read as a row position, which would answer nothing, as if there
/// were no data: a date without its dashes or a Unix time, or a year on a date index (`2024` on
/// `year1`). A year counts only past the rows held and every row the calendar has reached, so a
/// server catching up refuses nothing a synced one answers. Any other start past the rows keeps its
/// empty answer, where a client reading page by page stops.
fn check_start(index: Index, start: i64, total: usize) -> Result<()> {
    if start >= 20_000_000 && rows_stay_low(index) {
        return Err(past_any_row("start", start, index));
    }
    if start <= total as i64 || !index.is_date_based() {
        return Ok(());
    }
    let now = Timestamp::now();
    let year = |timestamp| i64::from(Date::from(timestamp).year());
    if !(year(Timestamp::new(INDEX_EPOCH))..=year(now)).contains(&start)
        || index.timestamp_to_index(now).is_some_and(|row| start <= row as i64)
    {
        return Ok(());
    }
    Err(Error::InvalidParam(format!(
        "start={start} is a row position, and {index} has {total} rows. For the year use start={start}-01-01"
    )))
}

/// Refuses an `end` that reads as a date without its dashes, which would answer every row. Any other
/// end past the rows is a cap: how programs say "to the last row".
fn check_end(index: Index, end: i64) -> Result<()> {
    if (20_090_103..=20_991_231).contains(&end) && rows_stay_low(index) {
        return Err(past_any_row("end", end, index));
    }
    Ok(())
}

/// What a series representation is tied to (see [`Query::resolve`]).
#[derive(Clone, Copy)]
pub enum SeriesAnchor {
    /// Every row lies below the reorg window of `SETTLED_DEPTH` blocks: the last block the rows
    /// depend on (for calendar indexes, the next period's first block).
    Historical(BlockHashPrefix),
    /// The range depends on the chain's length, reaches the reorg window, has a bound a block in
    /// it decides, or a series rewrites existing rows: the published tip.
    Tip(BlockHashPrefix),
}

/// Keeps selected plugins and the indexer's published bounds stable through
/// formatting.
///
/// Raw vectors are not exposed outside the protected read view, and a bounded
/// column cannot outlive the query that owns its pin.
pub struct ResolvedQuery {
    read: SeriesRead,
    /// The names asked, one per column.
    series: SeriesList,
    format: Format,
    index: Index,
    version: Version,
    start: usize,
    end: usize,
    anchor: SeriesAnchor,
    as_of: Option<Height>,
}

impl ResolvedQuery {
    pub fn format(&self) -> Format {
        self.format
    }

    /// The summed versions of the selected series.
    pub fn version(&self) -> Version {
        self.version
    }

    /// The selected rows, `start..end`.
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    pub fn anchor(&self) -> SeriesAnchor {
        self.anchor
    }

    /// The last block the rows hold data of; none for no rows.
    pub fn as_of(&self) -> Option<Height> {
        self.as_of
    }

    pub fn csv_filename(&self) -> String {
        let capacity = self.series.iter().map(|name| name.len()).sum::<usize>()
            + self.series.len()
            - 1
            + self.index.name().len()
            + 5;
        let mut filename = String::with_capacity(capacity);
        for (position, name) in self.series.iter().enumerate() {
            if position != 0 {
                filename.push('_');
            }
            filename.push_str(name);
        }
        write!(filename, "-{}.csv", self.index).unwrap();
        filename
    }
}
