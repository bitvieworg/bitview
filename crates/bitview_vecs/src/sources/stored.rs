use std::sync::Once;

use bitview_primitives::Day1;
use bitview_error::Result;
use bitview_primitives::{Height, Version};
use rangeindex::SharedRangeMap;
use schemars::JsonSchema;
use tracing::info;
use vecdb::{
    AnyStoredVec, AnyVec, Budgeted, Database, Formattable, ImportableVec, PcoVec, PcoVecValue,
    ReadableBoxedVec, ReadableCloneableVec, ReadableVec, Rw, Stamp, StorageMode, StoredVec,
    TypedVec, VecIndex, WritableVec,
};

use super::pass_on::pass_on;
use crate::{IndexSources, Midnight, read_sorted_optional};

type HeightVec<T> = PcoVec<Height, T, Budgeted>;

/// A stored per-block series without day closes, for one whose periods aren't its last blocks'
/// values: its day file is free for the day's own ([`crate::PeriodVec`]).
pub type BlockSeries<T, M = Rw> = <M as StorageMode>::Stored<HeightVec<T>>;

/// One stored per-block series and its shared, budgeted cache.
pub type CachedSeries<T, M = Rw> = <M as StorageMode>::Stored<StoredSeries<T>>;

pub fn import_cached<T: PcoVecValue>(
    db: &Database,
    name: &str,
    version: Version,
    indexes: &IndexSources,
) -> Result<CachedSeries<T>> {
    Ok(StoredSeries {
        height: PcoVec::import(db, name, version)?,
        day_closes: LastBlocks::import(db, name, version, indexes.first_height.day1.shared())?,
        midnights: None,
    })
}

/// [`import_cached`] for a series trailing windows are made from, as a running total: it also
/// keeps the blocks around midnights, where they start.
pub fn import_windowed<T: PcoVecValue>(
    db: &Database,
    name: &str,
    version: Version,
    indexes: &IndexSources,
) -> Result<CachedSeries<T>> {
    let midnights = LastBlocks::import(db, name, version, indexes.midnights.clone())?;
    Ok(StoredSeries {
        midnights: Some(midnights),
        ..import_cached(db, name, version, indexes)?
    })
}

/// A per-block series stored with its values at the last block of every closed day and, for one
/// that windows are made from, at the blocks around every midnight.
///
/// A day, week or month view asks for one block per period, and a compressed page holds about a
/// week of blocks, so reading those from the per-block vector decodes nearly all of it. The day
/// closes are the same values in a few pages. A trailing window over such a view also asks for the
/// block before each window: one shortly before some midnight ([`crate::Midnights`]). Readers take
/// a block from the first of the three that has it ([`SeriesReader`]).
pub struct StoredSeries<T: PcoVecValue> {
    height: HeightVec<T>,
    day_closes: LastBlocks<Day1, T>,
    midnights: Option<LastBlocks<Midnight, T>>,
}

/// The most ranges a write leaves to close to [`AnyStoredVec::write_held`]: at the tip a midnight
/// closes one day and keeps the blocks of its last 90 minutes. More are closed with the write:
/// a sync's blocks are then still in memory, and the first write over data from before these rows
/// reads its whole history once.
const CLOSED_LATER: usize = 64;

/// A per-block vector's values at the last block of each range of `starts`: row `r` is the value
/// right before `starts[r + 1]`, for the ranges the stored blocks close.
struct LastBlocks<I: VecIndex, T: PcoVecValue> {
    rows: PcoVec<I, T>,
    starts: SharedRangeMap<Height, I>,
}

impl<I: VecIndex, T: PcoVecValue> LastBlocks<I, T> {
    fn import(
        db: &Database,
        name: &str,
        version: Version,
        starts: SharedRangeMap<Height, I>,
    ) -> Result<Self> {
        Ok(Self {
            rows: PcoVec::import(db, name, version)?,
            starts,
        })
    }

    /// Before `height` is written: removes the rows its blocks on disk no longer back (after a
    /// truncation, reset or rollback), so a stop between the writes leaves the rows short, which
    /// readers fall back from, never stale. Then pushes the rows its blocks close, if they are more
    /// than `later`.
    fn prepare(&mut self, height: &HeightVec<T>, later: usize) -> vecdb::Result<()> {
        let starts = self.starts.load();
        let stored = height.stored_len();
        let backed = starts.closed(stored);
        if backed < self.rows.len() {
            self.rows.truncate_if_needed_at(backed)?;
            self.rows.write()?;
        }

        let pushed = height.pushed();
        let closing = self.rows.len()..starts.closed(stored + pushed.len());
        if closing.len() <= later {
            return Ok(());
        }
        // A range before the first block has no last block: its row is never read and holds the
        // first block's value.
        let last_blocks = starts
            .starts()
            .iter(closing.start + 1..closing.end + 1)
            .map(|start| start.to_usize().max(1) - 1)
            .collect::<Vec<_>>();
        let on_disk = last_blocks.partition_point(|&block| block < stored);
        let (stored_blocks, pushed_blocks) = last_blocks.split_at(on_disk);
        if closing.start == 0 && on_disk > CLOSED_LATER {
            say_filling();
        }
        // One sorted read, whatever the number of ranges: the first write over existing data
        // closes every range of its history.
        for value in read_sorted_optional(
            height,
            stored_blocks.iter().map(|&block| Some(block)),
            true,
        )
        .flatten()
        {
            self.rows.push(value);
        }
        if let Some(&block) = stored_blocks.get(self.rows.len() - closing.start) {
            return Err(vecdb::Error::short_read(height, block));
        }
        for &block in pushed_blocks {
            self.rows.push(pushed[block - stored]);
        }
        debug_assert_eq!(
            self.rows.len(),
            closing.end,
            "{}: the rows pushed do not end at the last range the blocks close",
            height.name()
        );
        Ok(())
    }

    /// Writes the rows [`Self::prepare`] pushed. Returns whether there were any.
    fn write(&mut self) -> vecdb::Result<bool> {
        Ok(!self.rows.pushed().is_empty() && self.rows.write()?)
    }

    fn read_only_clone(&self) -> LastBlocksReader<I, T> {
        LastBlocksReader {
            rows: StoredVec::read_only_clone(&self.rows),
            starts: self.starts.clone(),
        }
    }
}

/// The first write after an upgrade that keeps a new vector of last blocks takes longer than any
/// other: said once for all the series.
fn say_filling() {
    static SAID: Once = Once::new();
    SAID.call_once(|| {
        info!("Filling new day and midnight values from the stored series: once, in this update");
    });
}

impl<T: PcoVecValue> StoredSeries<T> {
    /// Runs one `write` of the per-block vector and keeps the last blocks' rows in step with it. The
    /// few a midnight adds are left to [`AnyStoredVec::write_held`]: the blocks they copy may have to
    /// be read back from disk, which must not delay the block. Readers take those from the per-block
    /// vector until then.
    fn write_with<R>(
        &mut self,
        write: impl FnOnce(&mut HeightVec<T>) -> vecdb::Result<R>,
    ) -> vecdb::Result<R> {
        self.prepare_last_blocks(CLOSED_LATER)?;
        let result = write(&mut self.height)?;
        self.write_last_blocks()?;
        Ok(result)
    }

    fn prepare_last_blocks(&mut self, later: usize) -> vecdb::Result<()> {
        self.day_closes.prepare(&self.height, later)?;
        if let Some(midnights) = &mut self.midnights {
            midnights.prepare(&self.height, later)?;
        }
        Ok(())
    }

    fn write_last_blocks(&mut self) -> vecdb::Result<bool> {
        let mut wrote = self.day_closes.write()?;
        if let Some(midnights) = &mut self.midnights {
            wrote |= midnights.write()?;
        }
        Ok(wrote)
    }
}

impl<T: PcoVecValue> AnyVec for StoredSeries<T> {
    pass_on!(AnyVec => height);

    fn len(&self) -> usize {
        self.height.len()
    }

    fn region_names(&self) -> Vec<String> {
        let midnights = self.midnights.iter().flat_map(|m| m.rows.region_names());
        [self.height.region_names(), self.day_closes.rows.region_names()]
            .into_iter()
            .flatten()
            .chain(midnights)
            .collect()
    }

    vecdb::any_vec_type_methods!(Height, T);
}

impl<T: PcoVecValue> TypedVec for StoredSeries<T> {
    type I = Height;
    type T = T;
}

impl<T: PcoVecValue> AnyStoredVec for StoredSeries<T> {
    pass_on!(AnyStoredVec => height);

    fn write(&mut self) -> vecdb::Result<bool> {
        self.write_with(AnyStoredVec::write)
    }

    fn hold(&mut self) -> vecdb::Result<bool> {
        self.write_with(AnyStoredVec::hold)
    }

    fn write_held(&mut self) -> vecdb::Result<bool> {
        let wrote = self.height.write_held()?;
        self.prepare_last_blocks(0)?;
        Ok(self.write_last_blocks()? || wrote)
    }

    fn any_write_checkpoint(&mut self, stamp: Stamp) -> vecdb::Result<()> {
        self.write_with(|height| height.any_write_checkpoint(stamp))
    }

    fn remove(self) -> vecdb::Result<()> {
        self.day_closes.rows.remove()?;
        if let Some(midnights) = self.midnights {
            midnights.rows.remove()?;
        }
        self.height.remove()
    }

    fn any_truncate_if_needed_at(&mut self, index: usize) -> vecdb::Result<()> {
        self.height.any_truncate_if_needed_at(index)
    }

    fn any_reset(&mut self) -> vecdb::Result<()> {
        self.height.any_reset()
    }
}

impl<T: PcoVecValue> WritableVec<Height, T> for StoredSeries<T> {
    pass_on!(WritableVec => height);

    fn truncate_if_needed_at(&mut self, index: usize) -> vecdb::Result<()> {
        self.height.truncate_if_needed_at(index)
    }

    fn reset(&mut self) -> vecdb::Result<()> {
        self.height.reset()
    }
}

/// The writer reads its own rows from the per-block vector alone.
impl<T: PcoVecValue> ReadableVec<Height, T> for StoredSeries<T> {
    pass_on!(ReadableVec => height);

    #[inline]
    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        self.height.read_sorted_into_at(indices, out);
    }
}

impl<T: PcoVecValue> ReadableCloneableVec<Height, T> for StoredSeries<T> {
    fn read_only_boxed_clone(&self) -> ReadableBoxedVec<Height, T> {
        StoredVec::read_only_clone(self).into_read_only_boxed()
    }
}

impl<T: PcoVecValue> StoredVec for StoredSeries<T> {
    type ReadOnly = SeriesReader<T>;

    fn read_only_clone(&self) -> SeriesReader<T> {
        SeriesReader {
            height: StoredVec::read_only_clone(&self.height),
            day_closes: self.day_closes.read_only_clone(),
            midnights: self.midnights.as_ref().map(LastBlocks::read_only_clone),
        }
    }
}

/// Reads a [`StoredSeries`]: every read returns the per-block vector's values, and a sorted read
/// takes the blocks that end a closed day from the day closes, those around midnights from theirs.
#[derive(Clone)]
pub struct SeriesReader<T: PcoVecValue> {
    height: <HeightVec<T> as StoredVec>::ReadOnly,
    day_closes: LastBlocksReader<Day1, T>,
    midnights: Option<LastBlocksReader<Midnight, T>>,
}

#[derive(Clone)]
struct LastBlocksReader<I: VecIndex, T: PcoVecValue> {
    rows: <PcoVec<I, T> as StoredVec>::ReadOnly,
    starts: SharedRangeMap<Height, I>,
}

impl<I: VecIndex, T: PcoVecValue> LastBlocksReader<I, T> {
    /// Appends the values at ascending `blocks` of a vector showing `len`: those that end a closed
    /// range from its row, the others from `rest`. Ends where `rest`'s values do.
    fn read_sorted_into(
        &self,
        len: usize,
        blocks: &[usize],
        out: &mut Vec<T>,
        rest: impl FnOnce(&[usize], &mut Vec<T>),
    ) {
        let starts = self.starts.load();
        // A row is read only for a range both vectors show closed: the open one, one whose row is
        // not written yet and a reader bounded below the writer take the block itself.
        let closed = starts.closed(len).min(self.rows.visible_len());
        let (Some(&first), true) = (blocks.first(), closed > 0) else {
            return rest(blocks, out);
        };
        // Row `r` is the block right before `starts[r + 1]`.
        let row = starts
            .starts()
            .partition_point_in(1..closed + 1, |start| start.to_usize() <= first)
            - 1;
        let mut ends = (row..closed)
            .zip(starts.starts().iter(row + 1..closed + 1))
            .map(|(row, end)| (row, end.to_usize()))
            .peekable();
        let mut rows = Vec::new();
        let mut others = Vec::new();
        let from_rows = blocks
            .iter()
            .map(|&block| {
                while ends.next_if(|&(_, end)| end <= block).is_some() {}
                let row = ends.peek().filter(|&&(_, end)| end == block + 1);
                match row {
                    Some(&(row, _)) => rows.push(row),
                    None => others.push(block),
                }
                row.is_some()
            })
            .collect::<Vec<_>>();
        if rows.is_empty() {
            return rest(blocks, out);
        }

        let values = self.rows.read_sorted_at(&rows);
        if values.len() < rows.len() {
            // Removed since the map was loaded: a rollback that reopens a day takes the rows around
            // its midnight, those of blocks it keeps too.
            return rest(blocks, out);
        }
        let mut rows = values.into_iter();
        let mut others_values = Vec::with_capacity(others.len());
        rest(&others, &mut others_values);
        let mut others = others_values.into_iter();
        out.reserve(blocks.len());
        out.extend(from_rows.into_iter().map_while(|from_row| {
            if from_row { rows.next() } else { others.next() }
        }));
    }
}

impl<T: PcoVecValue> AnyVec for SeriesReader<T> {
    pass_on!(AnyVec => height);

    fn len(&self) -> usize {
        self.height.len()
    }

    fn region_names(&self) -> Vec<String> {
        let midnights = self.midnights.iter().flat_map(|m| m.rows.region_names());
        [self.height.region_names(), self.day_closes.rows.region_names()]
            .into_iter()
            .flatten()
            .chain(midnights)
            .collect()
    }

    vecdb::any_vec_type_methods!(Height, T);
}

impl<T: PcoVecValue> TypedVec for SeriesReader<T> {
    type I = Height;
    type T = T;
}

impl<T: PcoVecValue> ReadableVec<Height, T> for SeriesReader<T> {
    // (A single block too: it is one page either way.)
    pass_on!(ReadableVec => height);

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<T>) {
        let len = self.height.visible_len();
        let from_height =
            |blocks: &[usize], out: &mut Vec<T>| self.height.read_sorted_into_at(blocks, out);
        self.day_closes
            .read_sorted_into(len, indices, out, |blocks, out| match &self.midnights {
                Some(midnights) => midnights.read_sorted_into(len, blocks, out, from_height),
                None => from_height(blocks, out),
            });
    }
}

bitview_traversable::leaf!(stored [T] StoredSeries<T> where
    T: PcoVecValue + Formattable + JsonSchema,
);

bitview_traversable::leaf!([T] SeriesReader<T> where
    T: PcoVecValue + Formattable + JsonSchema,
);
