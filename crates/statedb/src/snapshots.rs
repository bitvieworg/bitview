use crate::{
    snapshot::{MAX_RECORD, Packed, Snapshot},
    util::{atomic_write, invalid},
};
use bitview_exit::Exit;
use rayon::prelude::*;
use std::{
    fs::{self, File, OpenOptions},
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
};
/// The index of snapshots packed at `snapshot::PACKED_LEVEL`.
const MAGIC: &[u8; 8] = b"STAPAGE5";
const INDEX_HEADER: usize = 9;
const ROW: usize = 12;

/// Full snapshots, published so readers never see one change: appended to `data` and listed by
/// `pages` (replaced by rename); only a rewind truncates them. Readers keep the files they opened.
pub(crate) struct Snapshots {
    path: PathBuf,
    data: File,
    writable: bool,
    entries: Vec<(usize, u64, u64)>,
    end: u64,
    poisoned: bool,
}
impl Snapshots {
    pub fn open(path: &Path, writable: bool) -> Result<Self> {
        if writable {
            fs::create_dir_all(path)?;
        }
        let data = OpenOptions::new()
            .create(writable)
            .truncate(false)
            .read(true)
            .write(writable)
            .open(path.join("data"))?;
        if writable {
            data.try_lock().map_err(Error::other)?;
            remove_tips(path)?;
        }
        let pages_path = path.join("pages");
        let mut bytes = fs::read(&pages_path).or_else(|error| match error.kind() {
            ErrorKind::NotFound if writable => Ok(Vec::new()),
            _ => Err(error),
        })?;
        // Snapshots packed at PCO level 3 are dropped like a new store's: the length check below
        // truncates `data`, and the next advance lays them out again at the current level.
        let level_3 = bytes.starts_with(b"STAPAGE4");
        if writable && (bytes.is_empty() || level_3) {
            if !level_3 && data.metadata()?.len() != 0 {
                return Err(invalid("missing snapshot page index"));
            }
            bytes = [MAGIC.as_slice(), &[0]].concat();
            atomic_write(&pages_path, &bytes)?;
        }
        if bytes.len() < INDEX_HEADER
            || bytes.len() as u64 > MAX_RECORD
            || !(bytes.len() - INDEX_HEADER).is_multiple_of(ROW)
        {
            return Err(invalid("invalid snapshot page index length"));
        }
        if &bytes[..8] != MAGIC {
            return Err(invalid("unsupported snapshot page index"));
        }
        // Whether any snapshot is retained; older layouts also kept the tip in `data`, so fail.
        if bytes[8] != u8::from(bytes.len() > INDEX_HEADER) {
            return Err(invalid("unsupported snapshot page index layout; rebuild the state"));
        }
        let mut entries: Vec<(usize, u64, u64)> =
            Vec::with_capacity((bytes.len() - INDEX_HEADER) / ROW);
        let mut end = 0;
        for row in bytes[INDEX_HEADER..].as_chunks::<ROW>().0 {
            let h = u32::from_le_bytes(row[..4].try_into().unwrap()) as usize;
            let next = u64::from_le_bytes(row[4..].try_into().unwrap());
            if h > 100_000_000
                || entries.last().is_some_and(|&(prev, _, _)| prev >= h)
                || next < end
                || !(72..=MAX_RECORD).contains(&(next - end))
            {
                return Err(invalid("invalid snapshot page entry"));
            }
            entries.push((h, end, next - end));
            end = next;
        }
        // A reader may see snapshots appended after its index, or a rewind's truncation of
        // entries its index still lists (rewinds shorten the index first); a writer drops both.
        let len = data.metadata()?.len();
        if end > len {
            if writable {
                return Err(invalid("snapshot page index exceeds data"));
            }
            while entries.last().is_some_and(|&(_, at, n)| at + n > len) {
                entries.pop();
            }
            end = entries.last().map_or(0, |&(_, at, n)| at + n);
        }
        let this = Self {
            path: path.to_owned(),
            data,
            writable,
            entries,
            end,
            poisoned: false,
        };
        if writable && len != end {
            this.data.set_len(end)?;
            atomic_write(&pages_path, &this.index())?;
        }
        Ok(this)
    }
    fn index(&self) -> Vec<u8> {
        let mut index = Vec::with_capacity(INDEX_HEADER + self.entries.len() * ROW);
        index.extend_from_slice(MAGIC);
        index.push(u8::from(!self.entries.is_empty()));
        for &(h, at, n) in &self.entries {
            index.extend_from_slice(&(h as u32).to_le_bytes());
            index.extend_from_slice(&(at + n).to_le_bytes());
        }
        index
    }
    fn healthy(&self) -> Result<()> {
        if self.poisoned {
            Err(invalid(
                "snapshot update did not finish; reopen before reuse",
            ))
        } else {
            Ok(())
        }
    }
    /// Runs one write; a failure leaves the files mid-update, so later use must reopen.
    fn write(&mut self, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        debug_assert!(self.writable);
        debug_assert!(Exit::is_locked(), "snapshot write outside the exit lock");
        self.healthy()?;
        let result = f(self);
        self.poisoned = result.is_err();
        result
    }
    fn read(&self, entry: (usize, u64, u64), versions: (u64, u64)) -> Result<Option<Snapshot>> {
        self.healthy()?;
        let (h, at, n) = entry;
        let snapshot = Snapshot::open(&self.data, at, n as usize, versions)?;
        if snapshot.as_ref().is_some_and(|s| s.len != h) {
            return Err(invalid("snapshot page height mismatch"));
        }
        Ok(snapshot)
    }
    /// The retained snapshots past `after` through `end`, newest first, chosen by indexed height
    /// before any is opened.
    pub fn between(
        &self,
        after: usize,
        end: usize,
        versions: (u64, u64),
    ) -> impl DoubleEndedIterator<Item = Result<Option<Snapshot>>> + '_ {
        debug_assert!(after <= end);
        let to = self.entries.partition_point(|&(h, _, _)| h <= end);
        let from = self.entries.partition_point(|&(h, _, _)| h <= after);
        self.entries[from..to]
            .iter()
            .rev()
            .map(move |&e| self.read(e, versions))
    }
    /// Where the retained snapshots through `len` stop being one at each multiple of `interval`:
    /// `len` when none is missing, else the last of the run from the first.
    pub fn laid_out_through(&self, interval: usize, len: usize) -> usize {
        let through = self.entries.partition_point(|&(h, _, _)| h <= len);
        let laid = (self.entries[..through].iter())
            .zip(1..)
            .take_while(|&(&(h, _, _), k)| h == k * interval)
            .count();
        if laid == len / interval { len } else { laid * interval }
    }
    pub(crate) fn last_height(&self) -> Option<usize> {
        self.entries.last().map(|&(h, _, _)| h)
    }
    #[cfg(test)]
    pub(crate) fn heights(&self) -> Vec<usize> {
        self.entries.iter().map(|&(h, _, _)| h).collect()
    }
    /// Drops every snapshot past `start`: after a rewind they describe a replaced chain.
    pub fn truncate(&mut self, start: usize) -> Result<()> {
        self.write(|this| {
            let count = this.entries.partition_point(|&(h, _, _)| h <= start);
            if count < this.entries.len() {
                this.entries.truncate(count);
                this.end = this.entries.last().map_or(0, |&(_, at, n)| at + n);
                // Readers open the index before the data: shorten it before the data.
                atomic_write(&this.path.join("pages"), &this.index())?;
                this.data.set_len(this.end)?;
            }
            Ok(())
        })
    }
    /// Appends `state` as a retained snapshot.
    #[cfg(test)]
    pub(crate) fn retain(&mut self, state: &crate::State, versions: (u64, u64)) -> Result<()> {
        let counts: Vec<u64> = state.counts().iter().map(|&c| u64::from(c)).collect();
        self.retain_batch(&[(state.sats(), counts.as_slice(), state.hash())], versions)
    }
    /// Compresses `batch` (strictly ascending heights past the last retained snapshot) in parallel
    /// and appends them to `data` with one `pages` index update.
    pub fn retain_batch(
        &mut self,
        batch: &[(&[u64], &[u64], [u8; 32])],
        versions: (u64, u64),
    ) -> Result<()> {
        self.healthy()?;
        if batch.is_empty() {
            return Ok(());
        }
        debug_assert!(self.last_height().is_none_or(|h| h < batch[0].0.len()));
        debug_assert!(batch.windows(2).all(|w| w[0].0.len() < w[1].0.len()));
        let packed: Vec<Packed> = if batch.len() == 1 {
            let (sats, counts, hash) = batch[0];
            vec![Packed::encode(sats, counts, hash, versions)?]
        } else {
            batch
                .par_iter()
                .map(|&(sats, counts, hash)| Packed::encode(sats, counts, hash, versions))
                .collect::<Result<Vec<_>>>()?
        };
        self.write(|this| {
            for snapshot in &packed {
                let n = snapshot.write_at(&this.data, this.end)?;
                this.entries.push((snapshot.len, this.end, n));
                this.end += n;
            }
            atomic_write(&this.path.join("pages"), &this.index())
        })
    }
}
/// Removes what earlier releases kept of the newest state on disk: `tip`, the `prev` it replaced
/// and the page files `tips.<n>` they pointed into.
fn remove_tips(path: &Path) -> Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if matches!(&*name, "tip" | "prev" | "tip.next") || name.starts_with("tips.") {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
