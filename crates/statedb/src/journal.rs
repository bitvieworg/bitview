use crate::util::{atomic_write, invalid};
use bitview_exit::Exit;
use std::{
    fs::{self, File, OpenOptions},
    io::{BufWriter, Error, Result, Seek, SeekFrom, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
};

const MAGIC: &[u8; 8] = b"ORIGIN03";
const INDEX_BYTES: usize = 8;
const MAX_RECORD: usize = 128 * 1024 * 1024;

/// A single writer; readers borrow the published prefix. Unpublished tails are discarded on reopen.
/// Where each published record ends is read from the index file, by the writer too: in memory it
/// would be 8 bytes a block, for each journal.
pub(crate) struct Journal {
    path: PathBuf,
    data: BufWriter<File>,
    /// Where each published record ends.
    index: File,
    /// The records published, and where the last ends.
    committed: usize,
    committed_end: u64,
    /// Where each record pushed since the last commit ends.
    pending: Vec<u64>,
    pub version: u64,
    /// Declared last: fields drop in order, so the writer lock outlives `data`'s final flush.
    writer_lock: Option<File>,
}
impl Journal {
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_inner(path, true)
    }
    pub fn open_reader(path: &Path) -> Result<Self> {
        Self::open_inner(path, false)
    }
    fn open_inner(path: &Path, writable: bool) -> Result<Self> {
        if writable {
            fs::create_dir_all(path)?;
        }
        let lock = if writable {
            Some(
                OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(path.join("writer"))?,
            )
        } else {
            None
        };
        if let Some(lock) = &lock {
            lock.try_lock().map_err(Error::other)?;
        }
        let mut data = OpenOptions::new()
            .create(writable)
            .truncate(false)
            .read(true)
            .write(writable)
            .open(path.join("data"))?;
        let index = OpenOptions::new()
            .create(writable)
            .truncate(false)
            .read(true)
            .write(writable)
            .open(path.join("index"))?;
        let manifest = path.join("commit");
        // Manifest words: version, start height (always 0, kept for the format), count, data end.
        let published = manifest.try_exists()?;
        let (version, count, end) = if published {
            let bytes = fs::read(&manifest)?;
            if bytes.len() != 40 || &bytes[..8] != MAGIC {
                return Err(invalid("invalid origin journal manifest"));
            }
            let get = |i| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
            if get(16) != 0 {
                return Err(invalid("origin journal starts above genesis"));
            }
            (get(8), get(24) as usize, get(32))
        } else {
            if !writable {
                return Err(invalid("missing published journal"));
            }
            if data.metadata()?.len() != 0 || index.metadata()?.len() != 0 {
                return Err(invalid("missing commit for nonempty origin journal"));
            }
            (0, 0, 0)
        };
        let index_len = count
            .checked_mul(INDEX_BYTES)
            .ok_or_else(|| invalid("index overflow"))?;
        // A reader only reads below its ceiling: a rewind may be truncating the rest.
        if count > u32::MAX as usize
            || writable
                && (index.metadata()?.len() < index_len as u64 || data.metadata()?.len() < end)
        {
            return Err(invalid("incomplete committed journal"));
        }
        if count == 0 && end != 0 {
            return Err(invalid("empty journal has data"));
        }
        if writable {
            if count > 0 {
                let mut last = [0; INDEX_BYTES];
                index.read_exact_at(&mut last, (index_len - INDEX_BYTES) as u64)?;
                if u64::from_le_bytes(last) != end {
                    return Err(invalid("journal index does not match commit"));
                }
            }
            data.set_len(end)?;
            data.seek(SeekFrom::Start(end))?;
            index.set_len(index_len as u64)?;
        }
        let mut this = Self {
            path: path.to_owned(),
            writer_lock: lock,
            data: BufWriter::with_capacity(if writable { 1024 * 1024 } else { 0 }, data),
            index,
            committed: count,
            committed_end: end,
            pending: Vec::new(),
            version,
        };
        if !published {
            this.commit_inner(true)?;
        }
        Ok(this)
    }
    pub fn len(&self) -> usize {
        self.committed + self.pending.len()
    }
    /// Where the last record ends, published or not.
    fn end(&self) -> u64 {
        self.pending.last().copied().unwrap_or(self.committed_end)
    }
    fn write(&mut self, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        debug_assert!(self.writer_lock.is_some());
        f(self)
    }
    pub fn push(&mut self, bytes: &[u8]) -> Result<()> {
        if bytes.len() > MAX_RECORD || self.len() >= u32::MAX as usize {
            return Err(invalid("origin record exceeds limits"));
        }
        let end = self.end() + bytes.len() as u64;
        self.write(|this| {
            this.data.write_all(bytes)?;
            this.pending.push(end);
            Ok(())
        })
    }
    fn bounds(&self, height: usize) -> Result<(u64, u64)> {
        if height >= self.committed {
            return Err(invalid("height outside published origin history"));
        }
        // The index leaves out where genesis starts, 0.
        let mut offsets = [[0; INDEX_BYTES]; 2];
        let read = &mut offsets.as_flattened_mut()[if height == 0 { INDEX_BYTES } else { 0 }..];
        self.index
            .read_exact_at(read, (height.saturating_sub(1) * INDEX_BYTES) as u64)?;
        let [start, end] = offsets.map(u64::from_le_bytes);
        if end < start || end - start > MAX_RECORD as u64 || end > self.committed_end {
            return Err(invalid("invalid published journal offset"));
        }
        Ok((start, end))
    }
    pub(crate) fn read_prefix(&self, height: usize, bytes: &mut [u8]) -> Result<()> {
        let (start, end) = self.bounds(height)?;
        if end - start < bytes.len() as u64 {
            return Err(invalid("truncated record prefix"));
        }
        self.data.get_ref().read_exact_at(bytes, start)
    }
    pub(crate) fn read_batch(
        &self,
        height: usize,
        end: usize,
        index_bytes: &mut Vec<u8>,
        records: &mut Vec<usize>,
        bytes: &mut Vec<u8>,
    ) -> Result<()> {
        if height >= end || end > self.committed {
            return Err(invalid("range outside published origin history"));
        }
        let n = end - height;
        let first = height.saturating_sub(1);
        index_bytes.resize((n + usize::from(height > 0)) * INDEX_BYTES, 0);
        self.index
            .read_exact_at(index_bytes, (first * INDEX_BYTES) as u64)?;
        let offset = |entry: usize| {
            let at = (entry - first) * INDEX_BYTES;
            u64::from_le_bytes(index_bytes[at..at + INDEX_BYTES].try_into().unwrap())
        };
        let start = if height == 0 { 0 } else { offset(height - 1) };
        let mut previous = start;
        records.clear();
        for entry in height..end {
            let next = offset(entry);
            if next < previous || next > self.committed_end || next - previous > MAX_RECORD as u64 {
                return Err(invalid("invalid published journal offset"));
            }
            // A window holds a record and its successor, so large records remain readable;
            // ordinary windows stay bounded.
            if next - start > 1024 * 1024 && records.len() >= 2 {
                break;
            }
            records.push((next - start) as usize);
            previous = next;
        }
        bytes.resize((previous - start) as usize, 0);
        self.data.get_ref().read_exact_at(bytes, start)?;
        Ok(())
    }
    pub fn commit(&mut self) -> Result<()> {
        self.commit_inner(false)
    }
    fn commit_inner(&mut self, force: bool) -> Result<()> {
        self.write(|this| {
            if !force && this.pending.is_empty() {
                return Ok(());
            }
            this.data.flush()?;
            let bytes: Vec<u8> = this.pending.iter().flat_map(|end| end.to_le_bytes()).collect();
            this.index
                .write_all_at(&bytes, (this.committed * INDEX_BYTES) as u64)?;
            this.publish(this.len(), this.end())
        })
    }
    /// The commit: the manifest says how much of the files counts.
    fn publish(&mut self, count: usize, end: u64) -> Result<()> {
        debug_assert!(Exit::is_locked(), "journal commit outside the exit lock");
        let mut bytes = MAGIC.to_vec();
        for n in [self.version, 0, count as u64, end] {
            bytes.extend_from_slice(&n.to_le_bytes());
        }
        atomic_write(&self.path.join("commit"), &bytes)?;
        (self.committed, self.committed_end) = (count, end);
        self.pending.clear();
        Ok(())
    }
    pub fn truncate(&mut self, height: usize) -> Result<()> {
        if height > self.len() {
            return Err(invalid("invalid origin truncate"));
        }
        // Truncating at the end (the common update) only publishes an uncommitted tail.
        if height == self.len() {
            return self.commit();
        }
        if height > self.committed {
            self.commit()?;
        }
        self.write(|this| {
            this.data.flush()?;
            let end = match height.checked_sub(1) {
                Some(last) => this.bounds(last)?.1,
                None => 0,
            };
            this.publish(height, end)?;
            // First where the next record goes: a cut that fails then leaves a tail, which it writes over.
            this.data.get_mut().seek(SeekFrom::Start(end))?;
            this.data.get_mut().set_len(end)?;
            this.index.set_len((height * INDEX_BYTES) as u64)
        })
    }
    pub fn validate_version(&mut self, version: u64) -> Result<()> {
        self.write(|this| {
            if version != this.version {
                this.truncate(0)?;
                this.version = version;
                this.commit_inner(true)?;
            }
            Ok(())
        })
    }
}
