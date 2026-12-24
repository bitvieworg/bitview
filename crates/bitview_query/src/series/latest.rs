//! The series a search finds, each with its newest value.

use bitview_api::{LatestValue, Match, SearchLatest, SearchLatestQuery};
use bitview_primitives::{Height, SeriesName};
use serde_json::{Value, from_slice, value::RawValue};
use vecdb::ReadableVec;

use super::{Answer, Series, row_key};
use crate::{Error, Query, Result, pin::ReadPin};

impl Query {
    /// The series a search finds, each with its value at the published tip: one block for all of them.
    pub fn search_latest(&self, query: &SearchLatestQuery) -> Result<SearchLatest<Box<RawValue>>> {
        let found = self.registry().search(&query.q, *query.limit);
        let pin = self.pin_safe_lengths()?;
        let height = pin.lengths().last_height().ok_or_else(|| Error::updating())?;
        let time = self
            .indexer()
            .vecs()
            .blocks
            .timestamp
            .collect_one(height)
            .ok_or(Error::Internal("The published tip has no time"))?
            .to_iso8601();
        let series = found
            .series
            .iter()
            // (Asked for a date, today's value isn't the answer, whatever the series.)
            .map(|answer| self.latest_value(answer, answer.full && !found.dated, &pin, height))
            .collect::<Result<_>>()?;
        Ok(SearchLatest { height, time, searched_for: found.searched_for, series })
    }

    /// The value of a series found, in the row holding the block at `height`, `pin`'s last. A series whose rows
    /// end before that one has no value there, never an older one.
    fn latest_value(
        &self,
        answer: &Answer<'_>,
        full: bool,
        pin: &ReadPin,
        height: Height,
    ) -> Result<LatestValue<Box<RawValue>>> {
        let registry = self.registry();
        let id = SeriesName::from(answer.id);
        let (Some(info), Some(entry)) = (registry.series(id.as_str()).map(Series::info), registry.latest_entry(&id)) else {
            return Err(self.missing_series_error(&id));
        };
        let index = entry.index;
        let vec = pin
            .bounds()
            .bind(entry.vec)
            .ok_or(Error::Internal("Missing published series bound"))?
            .with_null_rows(entry.null_rows, entry.version());
        // A rollback is rewriting the row it hides: hidden, not missing.
        if pin.is_lowered() && vec.visible_len() < vec.bound() {
            return Err(Error::updating());
        }
        let row = vec.bound().checked_sub(1);
        let mut value = Vec::new();
        if let Some(row) = row.filter(|_| entry.available) {
            vec.write_json_value_at(row, &mut value)?;
        }
        if value.is_empty() {
            value.extend_from_slice(b"null");
        }
        Ok(LatestValue {
            id,
            matched: if full { Match::Full } else { Match::Closest },
            met: (answer.met * 100.0).floor() / 100.0,
            summary: info
                .description
                .as_deref()
                .and_then(|text| text.split("\n\n").next())
                .map(str::to_owned),
            value: from_slice(&value)?,
            unit: info.unit.as_deref().map(str::to_owned),
            index,
            unfinished: row.and_then(|row| self.unfinished_row(index, row, height)),
            row: row.map_or(Value::Null, |row| row_key(index, row)),
        })
    }
}
