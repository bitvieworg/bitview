//! Rows that can be read alone: each with its day, and beside them what they hold.

use bitview_api::{Format, UnfinishedRow};
use bitview_primitives::{Calendar, Height, Index, PERIOD_CLOCK, Timestamp};
use serde_json::{Map, Value, to_writer};
use vecdb::{ReadableVec, ValueWriter};

use super::{CSV_CELL_BYTES, JSON_CELL_BYTES, ResolvedQuery, SeriesRead};
use crate::{Query, Result};

/// The name of [`row_key`]'s column.
pub fn row_key_name(index: Index) -> &'static str {
    match (index, index.calendar()) {
        (_, Some(Calendar::Seconds(_))) => "time",
        (_, Some(_)) => "date",
        (Index::HalvingEpoch | Index::DifficultyEpoch, _) => "epoch",
        _ => index.name(),
    }
}

/// What names a row of `index`: its first day, its start in UTC where it is shorter than a day, else its number.
pub fn row_key(index: Index, row: usize) -> Value {
    if let Some(date) = index.index_to_date(row) {
        return date.to_string().into();
    }
    if let Some(time) = index.index_to_timestamp(row) {
        return time.to_iso8601().into();
    }
    row.into()
}

/// Whether a row's name doesn't date it, so that its time has a column.
fn has_time_column(index: Index) -> bool {
    matches!(index, Index::Height | Index::HalvingEpoch | Index::DifficultyEpoch)
}

/// Whether the table's own columns already say what `series` does: the row's date, time or number.
fn is_row_key(index: Index, series: &str) -> bool {
    ["date", "timestamp", row_key_name(index), index.name()].contains(&series)
}

/// What the cells that name and date a row weigh against the limit: a price each.
pub fn row_key_weight(index: Index) -> usize {
    size_of::<f64>() * (1 + usize::from(has_time_column(index)))
}

/// `30 minutes`, `4 hours`.
pub(super) fn hours_or_minutes(seconds: u32) -> String {
    match seconds / 60 {
        minutes @ ..60 => format!("{minutes} minutes"),
        minutes => format!("{} hours", minutes / 60),
    }
}

/// What [`row_key`] says of a row, with how long the row is, and the clock it goes by where a block dated ahead, by two
/// hours at most, moves much: in rows shorter than a day. (The reading rules say it for all.)
fn row_key_unit(index: Index) -> String {
    let span = match index.calendar() {
        Some(Calendar::Seconds(seconds)) => {
            let span = if seconds == 3600 { "an hour".to_owned() } else { hours_or_minutes(seconds) };
            return format!("Each row is {span}, starting at this time, UTC. {PERIOD_CLOCK}");
        }
        Some(Calendar::Days { size: 1, .. }) => return "Each row is a day, UTC.".to_owned(),
        Some(Calendar::Days { size: 7, .. }) => "a week".to_owned(),
        Some(Calendar::Days { size, .. }) => format!("{size} days"),
        Some(Calendar::Months { size: 1, .. }) => "a month".to_owned(),
        Some(Calendar::Months { size: 12, .. }) => "a year".to_owned(),
        Some(Calendar::Months { size: 120, .. }) => "ten years".to_owned(),
        Some(Calendar::Months { size, .. }) => format!("{size} months"),
        None => {
            return match index {
                Index::Height => "Each row is a block: its height.".to_owned(),
                _ if index.is_period() => {
                    format!(
                        "Each row is a {}: its number, from 0.",
                        index.name().replace('_', " ")
                    )
                }
                _ => "Each row's number, from 0.".to_owned(),
            };
        }
    };
    format!("Each row is {span}, starting on this day, UTC.")
}

/// A JSON cell, or its CSV: a string without its quotes, nothing for null. (Dates, times and numbers: none needs
/// quoting.)
pub(crate) fn write_cell(out: &mut Vec<u8>, cell: &Value, format: Format) -> Result<()> {
    match (format, cell) {
        (Format::CSV, Value::Null) => {}
        (Format::CSV, Value::String(text)) => out.extend_from_slice(text.as_bytes()),
        _ => to_writer(out, cell)?,
    }
    Ok(())
}

impl Query {
    /// The rows as a table: JSON as [`bitview_api::SeriesTable`], CSV its columns and rows alone. A block or an
    /// epoch, which its number doesn't date, has its time beside it.
    pub fn format_table(&self, resolved: ResolvedQuery) -> Result<Vec<u8>> {
        #[cfg(feature = "full-api")]
        let as_of = resolved.as_of;
        let ResolvedQuery {
            read,
            series,
            format,
            index,
            start,
            end,
            ..
        } = resolved;
        let times = self.row_times(index, start, end);
        let (names, vecs): (Vec<_>, Vec<_>) = series
            .iter()
            .zip(read.columns())
            .filter(|(name, _)| !is_row_key(index, self.canonical_series(name).unwrap_or(name)))
            .unzip();
        let columns = [row_key_name(index)]
            .into_iter()
            .chain(times.is_some().then_some("time"))
            .chain(names.iter().map(|name| name.as_str()))
            .collect::<Vec<_>>();
        let (cell_bytes, row_end) = match format {
            Format::CSV => (CSV_CELL_BYTES, b'\n'),
            Format::JSON => (JSON_CELL_BYTES, b']'),
        };
        let mut out = Vec::with_capacity((end - start) * columns.len() * cell_bytes + 1024);
        match format {
            Format::CSV => {
                out.extend_from_slice(columns.join(",").as_bytes());
                out.push(b'\n');
            }
            Format::JSON => {
                out.extend_from_slice(b"{\"columns\":");
                to_writer(&mut out, &columns)?;
                out.extend_from_slice(b",\"rows\":[");
            }
        }

        // One scope for every cell: each writer's own scope joins it instead of registering.
        let scope = vecs.first().map(|vec| vec.bounds().enter());
        let (from, to) = (Some(start as i64), Some(end as i64));
        let mut writers = vecs
            .iter()
            .map(|vec| vec.create_writer(from, to))
            .collect::<Vec<_>>();
        for row in start..end {
            if format == Format::JSON {
                out.extend_from_slice(if row > start { b",[" } else { b"[" });
            }
            write_cell(&mut out, &row_key(index, row), format)?;
            if let Some(times) = &times {
                let time = times.get(row - start).copied().flatten();
                out.push(b',');
                write_cell(&mut out, &time.map(Timestamp::to_iso8601).into(), format)?;
            }
            for writer in &mut writers {
                out.push(b',');
                match format {
                    Format::CSV => writer.write_next(&mut out),
                    Format::JSON => writer.write_next_json(&mut out),
                }?;
            }
            out.push(row_end);
        }
        drop(scope);
        if format == Format::CSV {
            return Ok(out);
        }

        let mut unit = Map::from_iter([(columns[0].to_owned(), row_key_unit(index).into())]);
        if times.is_some() {
            let whose = if index == Index::Height {
                "The block's"
            } else {
                "The epoch's first block's"
            };
            unit.insert(
                "time".to_owned(),
                format!("{whose} time, UTC, as its miner wrote it.").into(),
            );
        }
        for name in names {
            let series = self.series(name).ok_or_else(|| self.missing_series_error(name))?;
            unit.insert(name.to_string(), series.row_unit(index).into());
        }
        out.extend_from_slice(b"],\"unit\":");
        to_writer(&mut out, &unit)?;
        out.extend_from_slice(b",\"unfinished\":");
        let unfinished = read
            .tip_height()
            .filter(|_| start < end)
            .and_then(|tip| self.unfinished_row(index, end - 1, tip));
        to_writer(&mut out, &unfinished)?;
        let note = self.no_rows_note(&read, start)?;
        #[cfg(feature = "full-api")]
        let note = note.or_else(|| self.price_note(&series, index, start, as_of?));
        if let Some(note) = note {
            out.extend_from_slice(b",\"note\":");
            to_writer(&mut out, &note)?;
        }
        out.push(b'}');
        Ok(out)
    }

    /// Why a range that starts at row `start` holds none, where it starts after the latest block.
    pub(super) fn no_rows_note(&self, read: &SeriesRead, start: usize) -> Result<Option<String>> {
        // (A start past the rows there are was cut to their number, which is 0 for a series without any.)
        if start == 0 || start < read.rows()? {
            return Ok(None);
        }
        Ok(read.tip_height().and_then(|tip| {
            // The clock that gives a block its period.
            let time = self.plugins().series_mappings?.timestamp.monotonic.collect_one(tip)?.to_iso8601();
            Some(format!("Nothing there yet: what was asked starts after the latest block here, {}, of {time}.", *tip))
        }))
    }

    /// The time of each block `start..end`, or of each epoch's first block; `None` for an index whose rows name their
    /// day, or have none.
    pub(super) fn row_times(&self, index: Index, start: usize, end: usize) -> Option<Vec<Option<Timestamp>>> {
        let times = &self.indexer().vecs().blocks.timestamp;
        match index {
            Index::Height => Some(
                times
                    .collect_range_at(start, end)
                    .into_iter()
                    .map(Some)
                    .collect(),
            ),
            _ if has_time_column(index) => {
                let first = |row| self.plugins().series_mappings?.first_height_at(index, row);
                Some(
                    (start..end)
                        .map(|row| times.collect_one(first(row)?))
                        .collect(),
                )
            }
            _ => None,
        }
    }

    /// `row` when its period can still get a block after `tip`, the last one it holds data to.
    pub(super) fn unfinished_row(&self, index: Index, row: usize, tip: Height) -> Option<UnfinishedRow> {
        // Only a later block shows that a day is over; an epoch is over with its last one.
        let next = if index.is_date_based() {
            tip
        } else {
            tip.incremented()
        };
        (index.is_period() && self.first_row_at(index, next)? == row).then_some(())?;
        Some(UnfinishedRow {
            row: row_key(index, row),
            // The clock that gives a block its period: never before the row's own start.
            until: self
                .plugins()
                .series_mappings?
                .timestamp
                .monotonic
                .collect_one(tip)?
                .to_iso8601(),
            height: tip,
        })
    }
}
