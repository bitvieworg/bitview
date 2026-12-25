use crate::{
    AnyExportableVec, Result, ValueWriter, Version, i64_to_usize,
    traits::formattable::EMPTY_CSV_CELL,
};

use super::{BoundedWriter, ReadBounds};

/// An exported vector read through explicit per-index bounds.
///
/// Every operation reinstalls these bounds for nested lazy inputs, including
/// after a thread handoff. This deliberately does not implement the unbounded
/// vector traits or expose the underlying vector.
#[derive(Clone, Copy)]
pub struct BoundedVec<'a> {
    source: &'a dyn AnyExportableVec,
    bounds: &'a ReadBounds,
    limit: usize,
    null_rows: usize,
    version: Version,
}

impl<'a> BoundedVec<'a> {
    pub(super) fn new(
        source: &'a dyn AnyExportableVec,
        bounds: &'a ReadBounds,
        limit: usize,
    ) -> Self {
        Self {
            source,
            bounds,
            limit,
            null_rows: 0,
            version: source.version(),
        }
    }

    /// The first `null_rows` rows read as null whatever the vector holds there, and `version` says
    /// it for these answers.
    pub fn with_null_rows(mut self, null_rows: usize, version: Version) -> Self {
        self.null_rows = null_rows;
        self.version = version;
        self
    }

    pub fn name(&self) -> &str {
        self.source.name()
    }

    /// The bounds every operation installs: entering them once around many operations makes
    /// theirs join that scope.
    pub fn bounds(&self) -> &'a ReadBounds {
        self.bounds
    }

    pub fn version(&self) -> Version {
        self.version
    }

    pub fn value_type_name(&self) -> &'static str {
        self.source.value_type_name()
    }

    pub fn visible_len(&self) -> usize {
        self.bounds.scope(|| self.source.len().min(self.limit))
    }

    /// The published bound of this vector's index: [`Self::visible_len`] ends below it where the
    /// vector holds fewer rows.
    pub fn bound(&self) -> usize {
        self.limit
    }

    fn range(&self, from: Option<usize>, to: Option<usize>) -> (usize, usize) {
        let len = self.visible_len();
        let to = to.unwrap_or(len).min(len);
        (from.unwrap_or(0).min(to), to)
    }

    fn signed_range(&self, from: Option<i64>, to: Option<i64>) -> (usize, usize) {
        let len = self.visible_len();
        let to = to.map(|to| i64_to_usize(to, len)).unwrap_or(len);
        let from = from.map(|from| i64_to_usize(from, len)).unwrap_or(0);
        (from.min(to), to)
    }

    /// The first of rows `from..to` that isn't null by [`Self::with_null_rows`].
    fn first_read(&self, from: usize, to: usize) -> usize {
        self.null_rows.clamp(from, to)
    }

    fn range_count(&self, from: Option<i64>, to: Option<i64>) -> usize {
        let (from, to) = self.signed_range(from, to);
        to - from
    }

    pub fn range_weight(&self, from: Option<i64>, to: Option<i64>) -> usize {
        self.range_count(from, to)
            .saturating_mul(self.source.value_size())
    }

    pub fn write_json(
        &self,
        from: Option<usize>,
        to: Option<usize>,
        buf: &mut Vec<u8>,
    ) -> Result<()> {
        let (from, to) = self.range(from, to);
        let read = self.first_read(from, to);
        let array = buf.len();
        for _ in from..read {
            buf.extend_from_slice(b",null");
        }
        let values = buf.len();
        self.bounds
            .scope(|| self.source.write_json(Some(read), Some(to), buf))?;
        // The nulls and the values are one array: its bracket goes before the first null.
        if from < read {
            buf[array] = b'[';
            if read < to {
                buf[values] = b',';
            } else {
                buf.remove(values);
            }
        }
        Ok(())
    }

    /// Whether [`Self::read_f64`] goes through each value's decimal.
    pub fn decimal_f64(&self) -> bool {
        self.source.decimal_f64()
    }

    /// Rows `from..to` as numbers, `null` as NaN; `None` when the values aren't numbers.
    pub fn read_f64(&self, from: usize, to: usize) -> Result<Option<Vec<f64>>> {
        let (from, to) = self.range(Some(from), Some(to));
        let read = self.first_read(from, to);
        let mut out = Vec::with_capacity(to - from);
        out.resize(read - from, f64::NAN);
        // (All null, no row is read, only whether the type is a number.)
        let is_number = self.bounds.scope(|| self.source.read_f64(read, to, &mut out))?;
        Ok(is_number.then_some(out))
    }

    pub fn write_json_value_at(&self, index: usize, buf: &mut Vec<u8>) -> Result<()> {
        if index >= self.visible_len() {
            return Ok(());
        }
        if index < self.null_rows {
            buf.extend_from_slice(b"null");
            return Ok(());
        }
        self.bounds
            .scope(|| self.source.write_json_value_at(index, buf))
    }

    pub fn write_csv_column(
        &self,
        from: Option<usize>,
        to: Option<usize>,
        buf: &mut Vec<u8>,
    ) -> Result<()> {
        let (from, to) = self.range(from, to);
        let read = self.first_read(from, to);
        for _ in from..read {
            buf.extend_from_slice(EMPTY_CSV_CELL);
            buf.push(b'\n');
        }
        self.bounds
            .scope(|| self.source.write_csv_column(Some(read), Some(to), buf))
    }

    pub fn create_writer(&self, from: Option<i64>, to: Option<i64>) -> BoundedWriter<'a> {
        let (from, to) = self.signed_range(from, to);
        let read = self.first_read(from, to);
        let values = self
            .bounds
            .scope(|| self.source.create_writer(Some(read as i64), Some(to as i64)));
        let writer = if from < read {
            Box::new(NullsThen(read - from, values))
        } else {
            values
        };
        BoundedWriter::new(writer, self.bounds)
    }
}

/// So many nulls, each an empty cell within a row, then the values.
struct NullsThen<'a>(usize, Box<dyn ValueWriter + 'a>);

impl ValueWriter for NullsThen<'_> {
    fn write_next(&mut self, buf: &mut Vec<u8>) -> Result<()> {
        if self.0 == 0 {
            return self.1.write_next(buf);
        }
        self.0 -= 1;
        Ok(())
    }

    fn write_next_json(&mut self, buf: &mut Vec<u8>) -> Result<()> {
        if self.0 == 0 {
            return self.1.write_next_json(buf);
        }
        self.0 -= 1;
        buf.extend_from_slice(b"null");
        Ok(())
    }
}
