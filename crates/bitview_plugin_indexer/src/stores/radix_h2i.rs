use std::{
    cmp::Ordering,
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    ops::{Bound, RangeBounds},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::Arc,
};

use bitview_primitives::{AddrHash, AddrTypeId, TypeIndex};
use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_store::set_nocache;

const MAGIC: &[u8; 8] = b"BVH2I001";
const FORMAT_VERSION: u32 = 1;
const HEADER_SIZE: u64 = 32;
/// Use 24-bit radix buckets (64 MiB offset table, 9 B/entry) at or above 4M addresses, and
/// 16-bit radix buckets (256 KiB offset table, 10 B/entry) below.
pub(crate) const RADIX24_THRESHOLD: usize = 4_000_000;
/// Stack buffer for a single bucket point lookup (455 x 9 B; Poisson max on 550M / 2^24 is ~90).
const STACK_BUCKET_BYTES: usize = 4096;
/// Target entries per range-scan refill (covers the 100-entry `hash-prefix` limit in one batch).
const RANGE_CHUNK_ENTRIES: usize = 256;
/// Consecutive bucket offsets read in one `pread` during range scans (4 KiB + 4 B).
const OFFSET_BATCH_BUCKETS: usize = 1024;

/// Static radix-bucketed `AddrHash -> TypeIndex` table for frozen addresses of one [`AddrTypeId`].
///
/// Layout:
/// - `[0..32)`: header (`magic`, `version`, `frozen_addr_count`, `bucket_bits`, `entry_count`, `reserved`).
/// - `[32..data_offset)`: `((1 << bucket_bits) + 1)` little-endian `u32` cumulative entry offsets.
/// - `[data_offset..)`: sorted `(suffix, type_index_le)` entries, where `suffix` is the remaining
///   `8 - bucket_bits/8` big-endian bytes of `AddrHash` (`5 B` for 24-bit -> `9 B/entry`).
///
/// Entries are strictly ordered by big-endian `AddrHash` (`u64`), so both point lookups and
/// prefix range scans (`addr_hash_range`) execute directly against the file.
pub(crate) struct RadixH2i {
    file: File,
    file_len: u64,
    frozen_addr_count: u32,
    bucket_bits: u32,
    entry_count: u32,
    suffix_bytes: usize,
    entry_size: usize,
    data_offset: u64,
}

impl RadixH2i {
    pub(crate) fn path_in(stores_dir: &Path, id: AddrTypeId) -> PathBuf {
        stores_dir.join(format!("h2i_frozen_{}.bin", id as usize))
    }

    pub(crate) fn open_if_exists(stores_dir: &Path, id: AddrTypeId) -> Result<Option<Self>> {
        let path = Self::path_in(stores_dir, id);
        let file = match File::open(&path) {
            Ok(f) => f,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err.into()),
        };
        Self::from_file(file).map(Some)
    }

    fn from_file(file: File) -> Result<Self> {
        let file_len = file.metadata()?.len();
        if file_len < HEADER_SIZE {
            return Err(Error::InvalidData("h2i_frozen header truncated"));
        }
        let mut hdr = [0u8; HEADER_SIZE as usize];
        file.read_exact_at(&mut hdr, 0)?;
        if &hdr[..8] != MAGIC {
            return Err(Error::InvalidData("h2i_frozen magic mismatch"));
        }
        let version = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
        if version != FORMAT_VERSION {
            return Err(Error::InvalidData("h2i_frozen version mismatch"));
        }
        let frozen_addr_count = u32::from_le_bytes(hdr[12..16].try_into().unwrap());
        let bucket_bits = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
        let entry_count = u32::from_le_bytes(hdr[20..24].try_into().unwrap());
        if bucket_bits != 16 && bucket_bits != 24 {
            return Err(Error::InvalidData("h2i_frozen invalid bucket_bits"));
        }
        let suffix_bytes = 8 - (bucket_bits as usize / 8);
        let entry_size = suffix_bytes + 4;
        let num_buckets = 1u64 << bucket_bits;
        let data_offset = HEADER_SIZE + (num_buckets + 1) * 4;
        let expected_len = data_offset + u64::from(entry_count) * (entry_size as u64);
        if file_len != expected_len {
            return Err(Error::InvalidData("h2i_frozen length mismatch"));
        }
        Ok(Self {
            file,
            file_len,
            frozen_addr_count,
            bucket_bits,
            entry_count,
            suffix_bytes,
            entry_size,
            data_offset,
        })
    }

    pub(crate) fn frozen_addr_count(&self) -> u32 {
        self.frozen_addr_count
    }

    pub(crate) fn file_len(&self) -> u64 {
        self.file_len
    }

    pub(crate) fn get(&self, hash: &AddrHash) -> Result<Option<TypeIndex>> {
        let key = (**hash).to_be_bytes();
        let (bucket, needle) = if self.bucket_bits == 24 {
            let b = ((key[0] as usize) << 16) | ((key[1] as usize) << 8) | (key[2] as usize);
            (b, &key[3..8])
        } else {
            let b = ((key[0] as usize) << 8) | (key[1] as usize);
            (b, &key[2..8])
        };

        let mut off_buf = [0u8; 8];
        self.file
            .read_exact_at(&mut off_buf, HEADER_SIZE + (bucket as u64) * 4)?;
        let start = u32::from_le_bytes(off_buf[0..4].try_into().unwrap());
        let end = u32::from_le_bytes(off_buf[4..8].try_into().unwrap());
        if start > end || end > self.entry_count {
            return Err(Error::InvalidData("h2i_frozen corrupt bucket offset"));
        }
        if start == end {
            return Ok(None);
        }

        let count = (end - start) as usize;
        let byte_len = count * self.entry_size;
        let read_pos = self.data_offset + u64::from(start) * (self.entry_size as u64);

        let mut stack_buf = [0u8; STACK_BUCKET_BYTES];
        let mut heap_buf;
        let slice: &mut [u8] = if byte_len <= STACK_BUCKET_BYTES {
            &mut stack_buf[..byte_len]
        } else {
            heap_buf = vec![0u8; byte_len];
            &mut heap_buf
        };
        self.file.read_exact_at(slice, read_pos)?;

        let es = self.entry_size;
        let sb = self.suffix_bytes;
        let mut lo = 0usize;
        let mut hi = count;
        while lo < hi {
            let mid = lo + ((hi - lo) >> 1);
            let off = mid * es;
            match slice[off..off + sb].cmp(needle) {
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
                Ordering::Equal => {
                    let ti = u32::from_le_bytes(slice[off + sb..off + es].try_into().unwrap());
                    return Ok(Some(TypeIndex::from(ti)));
                }
            }
        }
        Ok(None)
    }

    pub(crate) fn range(self: &Arc<Self>, range: impl RangeBounds<AddrHash>) -> RadixH2iRange {
        let start = match range.start_bound() {
            Bound::Included(h) => **h,
            Bound::Excluded(h) => match (**h).checked_add(1) {
                Some(v) => v,
                None => return RadixH2iRange::empty(Arc::clone(self)),
            },
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(h) => **h,
            Bound::Excluded(h) => match (**h).checked_sub(1) {
                Some(v) => v,
                None => return RadixH2iRange::empty(Arc::clone(self)),
            },
            Bound::Unbounded => u64::MAX,
        };
        if start > end {
            return RadixH2iRange::empty(Arc::clone(self));
        }

        let shift = 64 - self.bucket_bits;
        let start_bucket = (start >> shift) as u32;
        let end_bucket = (end >> shift) as u32;
        RadixH2iRange {
            table: Arc::clone(self),
            start,
            end,
            next_bucket: start_bucket,
            end_bucket,
            done: false,
            buf: Vec::new(),
            pos: 0,
        }
    }

    fn decode_entry(&self, bucket: u32, raw: &[u8]) -> (AddrHash, TypeIndex) {
        let mut key_bytes = [0u8; 8];
        let prefix_bytes = (self.bucket_bits / 8) as usize;
        if prefix_bytes == 3 {
            key_bytes[0] = (bucket >> 16) as u8;
            key_bytes[1] = (bucket >> 8) as u8;
            key_bytes[2] = bucket as u8;
        } else {
            key_bytes[0] = (bucket >> 8) as u8;
            key_bytes[1] = bucket as u8;
        }
        key_bytes[prefix_bytes..8].copy_from_slice(&raw[..self.suffix_bytes]);
        let ti = u32::from_le_bytes(
            raw[self.suffix_bytes..self.entry_size]
                .try_into()
                .unwrap(),
        );
        (AddrHash::new(u64::from_be_bytes(key_bytes)), TypeIndex::from(ti))
    }
}

/// Forward range iterator over a [`RadixH2i`] table in strict ascending `AddrHash` order.
pub(crate) struct RadixH2iRange {
    table: Arc<RadixH2i>,
    start: u64,
    end: u64,
    next_bucket: u32,
    end_bucket: u32,
    done: bool,
    buf: Vec<(AddrHash, TypeIndex)>,
    pos: usize,
}

impl RadixH2iRange {
    fn empty(table: Arc<RadixH2i>) -> Self {
        Self {
            table,
            start: 1,
            end: 0,
            next_bucket: 0,
            end_bucket: 0,
            done: true,
            buf: Vec::new(),
            pos: 0,
        }
    }

    fn refill(&mut self) -> Result<()> {
        self.buf.clear();
        self.pos = 0;
        let es = self.table.entry_size;
        let mut off_raw = [0u8; (OFFSET_BATCH_BUCKETS + 1) * 4];
        let mut offs = [0u32; OFFSET_BATCH_BUCKETS + 1];
        let mut raw = Vec::new();

        while !self.done && self.buf.len() < RANGE_CHUNK_ENTRIES {
            let b0 = self.next_bucket;
            let remaining = (self.end_bucket - b0) as usize + 1;
            let batch_buckets = remaining.min(OFFSET_BATCH_BUCKETS);
            let off_bytes = &mut off_raw[..(batch_buckets + 1) * 4];
            self.table
                .file
                .read_exact_at(off_bytes, HEADER_SIZE + u64::from(b0) * 4)?;

            let first_s = u32::from_le_bytes(off_bytes[0..4].try_into().unwrap());
            if first_s > self.table.entry_count {
                return Err(Error::InvalidData("h2i_frozen corrupt bucket offset"));
            }
            offs[0] = first_s;

            let target = RANGE_CHUNK_ENTRIES - self.buf.len();
            let mut take = 0usize;
            let mut prev = first_s;
            for (k, chunk) in off_bytes[4..].as_chunks::<4>().0.iter().enumerate() {
                let e = u32::from_le_bytes(*chunk);
                if prev > e || e > self.table.entry_count {
                    return Err(Error::InvalidData("h2i_frozen corrupt bucket offset"));
                }
                offs[k + 1] = e;
                prev = e;
                take = k + 1;
                if (e - first_s) as usize >= target {
                    break;
                }
            }

            let last_bucket = b0 + (take as u32) - 1;
            if last_bucket == self.end_bucket {
                self.done = true;
            } else {
                self.next_bucket = last_bucket + 1;
            }

            let last_e = offs[take];
            if last_e == first_s {
                continue;
            }
            let total_entries = (last_e - first_s) as usize;
            raw.resize(total_entries * es, 0);
            self.table.file.read_exact_at(
                &mut raw,
                self.table.data_offset + u64::from(first_s) * (es as u64),
            )?;

            for (k, pair) in offs[..=take].windows(2).enumerate() {
                let s = pair[0];
                let e = pair[1];
                if s == e {
                    continue;
                }
                let bucket = b0 + k as u32;
                let rel_start = (s - first_s) as usize;
                let rel_end = (e - first_s) as usize;
                for idx in rel_start..rel_end {
                    let (hash, ti) =
                        self.table.decode_entry(bucket, &raw[idx * es..(idx + 1) * es]);
                    let hv = *hash;
                    if hv < self.start {
                        continue;
                    }
                    if hv > self.end {
                        self.done = true;
                        return Ok(());
                    }
                    self.buf.push((hash, ti));
                }
            }
        }
        Ok(())
    }
}

impl Iterator for RadixH2iRange {
    type Item = Result<(AddrHash, TypeIndex)>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.buf.len() {
            if self.done {
                return None;
            }
            if let Err(err) = self.refill() {
                self.done = true;
                return Some(Err(err));
            }
            if self.pos >= self.buf.len() {
                return None;
            }
        }
        let item = self.buf[self.pos];
        self.pos += 1;
        Some(Ok(item))
    }
}

/// Merges a frozen [`RadixH2iRange`] and a live Fjall `h2i` range in strict ascending `AddrHash` order.
pub(crate) struct MergedAddrHashRange<L> {
    frozen: Option<RadixH2iRange>,
    live: L,
    next_frozen: Option<Result<(AddrHash, TypeIndex)>>,
    next_live: Option<Result<(AddrHash, TypeIndex)>>,
}

impl<L> MergedAddrHashRange<L>
where
    L: Iterator<Item = Result<(AddrHash, TypeIndex)>>,
{
    pub(crate) fn new(mut frozen: Option<RadixH2iRange>, mut live: L) -> Self {
        let next_frozen = frozen.as_mut().and_then(Iterator::next);
        let next_live = live.next();
        Self {
            frozen,
            live,
            next_frozen,
            next_live,
        }
    }
}

impl<L> Iterator for MergedAddrHashRange<L>
where
    L: Iterator<Item = Result<(AddrHash, TypeIndex)>>,
{
    type Item = Result<(AddrHash, TypeIndex)>;

    fn next(&mut self) -> Option<Self::Item> {
        match (&self.next_frozen, &self.next_live) {
            (Some(Err(_)), _) => {
                let err = self.next_frozen.take();
                self.frozen = None;
                err
            }
            (_, Some(Err(_))) => self.next_live.take(),
            (Some(Ok((fh, _))), Some(Ok((lh, _)))) => match fh.cmp(lh) {
                Ordering::Less => {
                    let out = self.next_frozen.take();
                    self.next_frozen = self.frozen.as_mut().and_then(Iterator::next);
                    out
                }
                Ordering::Greater => {
                    let out = self.next_live.take();
                    self.next_live = self.live.next();
                    out
                }
                Ordering::Equal => {
                    // Prefer live over frozen if an identical hash ever exists in both.
                    let out = self.next_live.take();
                    self.next_live = self.live.next();
                    self.next_frozen = self.frozen.as_mut().and_then(Iterator::next);
                    out
                }
            },
            (Some(_), None) => {
                let out = self.next_frozen.take();
                self.next_frozen = self.frozen.as_mut().and_then(Iterator::next);
                out
            }
            (None, Some(_)) => {
                let out = self.next_live.take();
                self.next_live = self.live.next();
                out
            }
            (None, None) => None,
        }
    }
}

/// Streaming writer for `h2i_frozen_{id}.bin`. Receives sorted `(addr_hash, type_index)` chunks
/// in strict ascending `addr_hash` order, then writes the header and cumulative bucket offset
/// table and atomically renames into place.
pub(crate) struct RadixH2iWriter {
    tmp_path: PathBuf,
    final_path: PathBuf,
    file: File,
    frozen_addr_count: u32,
    bucket_bits: u32,
    entry_size: usize,
    entry_count: u32,
    counts: Vec<u32>,
    out_buf: Vec<u8>,
    finished: bool,
}

impl RadixH2iWriter {
    pub(crate) fn create(
        stores_dir: &Path,
        id: AddrTypeId,
        frozen_addr_count: u32,
        bucket_bits: u32,
    ) -> io::Result<Self> {
        debug_assert!(bucket_bits == 16 || bucket_bits == 24);
        let suffix_bytes = 8 - (bucket_bits as usize / 8);
        let entry_size = suffix_bytes + 4;
        let num_buckets = 1usize << bucket_bits;
        let data_offset = HEADER_SIZE + ((num_buckets as u64) + 1) * 4;

        let final_path = RadixH2i::path_in(stores_dir, id);
        let tmp_path = stores_dir.join(format!("h2i_frozen_{}.bin.tmp", id as usize));
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        set_nocache(&file);
        file.seek(SeekFrom::Start(data_offset))?;

        Ok(Self {
            tmp_path,
            final_path,
            file,
            frozen_addr_count,
            bucket_bits,
            entry_size,
            entry_count: 0,
            counts: vec![0u32; num_buckets + 1],
            out_buf: Vec::with_capacity(4 * 1024 * 1024),
            finished: false,
        })
    }

    pub(crate) fn write_sorted_chunk(
        &mut self,
        entries: impl ExactSizeIterator<Item = (u64, u32)>,
    ) -> io::Result<()> {
        const FLUSH_THRESHOLD: usize = 4 * 1024 * 1024 - 16;
        let count = entries.len();
        let shift = 64 - self.bucket_bits;
        let suffix_start = (self.bucket_bits / 8) as usize;
        for (k, ti) in entries {
            let bucket = (k >> shift) as usize;
            self.counts[bucket + 1] += 1;
            let kbytes = k.to_be_bytes();
            self.out_buf.extend_from_slice(&kbytes[suffix_start..8]);
            self.out_buf.extend_from_slice(&ti.to_le_bytes());
            if self.out_buf.len() >= FLUSH_THRESHOLD {
                self.file.write_all(&self.out_buf)?;
                self.out_buf.clear();
            }
        }
        self.entry_count = self
            .entry_count
            .checked_add(count as u32)
            .expect("entry_count fits in u32");
        Ok(())
    }

    pub(crate) fn finish(mut self) -> Result<RadixH2i> {
        debug_assert!(
            Exit::is_locked(),
            "h2i_frozen published outside the exit lock"
        );
        if !self.out_buf.is_empty() {
            self.file.write_all(&self.out_buf)?;
            self.out_buf.clear();
        }

        let mut acc = 0u32;
        for slot in &mut self.counts {
            acc += *slot;
            *slot = acc;
        }
        debug_assert_eq!(acc, self.entry_count);

        let mut hdr = [0u8; HEADER_SIZE as usize];
        hdr[..8].copy_from_slice(MAGIC);
        hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&self.frozen_addr_count.to_le_bytes());
        hdr[16..20].copy_from_slice(&self.bucket_bits.to_le_bytes());
        hdr[20..24].copy_from_slice(&self.entry_count.to_le_bytes());

        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&hdr)?;

        let mut off_chunk = Vec::with_capacity(1024 * 1024);
        for &off in &self.counts {
            off_chunk.extend_from_slice(&off.to_le_bytes());
            if off_chunk.len() >= 1024 * 1024 {
                self.file.write_all(&off_chunk)?;
                off_chunk.clear();
            }
        }
        if !off_chunk.is_empty() {
            self.file.write_all(&off_chunk)?;
        }
        self.file.flush()?;
        let expected_len = HEADER_SIZE
            + (self.counts.len() as u64) * 4
            + u64::from(self.entry_count) * (self.entry_size as u64);
        debug_assert_eq!(self.file.metadata()?.len(), expected_len);
        fs::rename(&self.tmp_path, &self.final_path)?;
        self.finished = true;
        // Open without F_NOCACHE so serving lookups populate the OS page cache for the offset table.
        let file = File::open(&self.final_path)?;
        RadixH2i::from_file(file)
    }
}

impl Drop for RadixH2iWriter {
    fn drop(&mut self) {
        if !self.finished {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip_with_bits(bucket_bits: u32) {
        let dir = std::env::temp_dir().join(format!(
            "bv_radix_h2i_test_{}_{}",
            bucket_bits,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mut entries: Vec<(u64, u32)> = (0u32..40_000)
            .map(|i| {
                let k = if i < 500 {
                    u64::from(i) * 131 + 7
                } else {
                    u64::from(i)
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        .rotate_left(19)
                };
                (k, i)
            })
            .collect();
        entries.sort_unstable_by_key(|&(k, _)| k);

        let mut writer =
            RadixH2iWriter::create(&dir, AddrTypeId::P2PKH, 40_000, bucket_bits).unwrap();
        for chunk in entries.chunks(6_123) {
            writer.write_sorted_chunk(chunk.iter().copied()).unwrap();
        }
        let exit = Exit::new();
        let table = {
            let _lock = exit.lock();
            Arc::new(writer.finish().unwrap())
        };
        assert_eq!(table.frozen_addr_count(), 40_000);

        for &(k, ti) in &entries {
            assert_eq!(table.get(&AddrHash::new(k)).unwrap(), Some(TypeIndex::from(ti)));
        }

        // Prefix range scan matches sorted entries exactly.
        let lo = entries[100].0;
        let hi = entries[12_345].0;
        let got: Vec<(u64, u32)> = table
            .range(AddrHash::new(lo)..AddrHash::new(hi))
            .map(|r| {
                let (h, t) = r.unwrap();
                (*h, u32::from(t))
            })
            .collect();
        assert_eq!(got, entries[100..12_345]);

        // Merged iterator interleaves live + frozen in strict ascending order.
        let live: Vec<Result<(AddrHash, TypeIndex)>> = vec![
            Ok((AddrHash::new(lo + 1), TypeIndex::from(40_001u32))),
            Ok((AddrHash::new(hi - 1), TypeIndex::from(40_002u32))),
        ];
        let merged: Vec<(u64, u32)> = MergedAddrHashRange::new(
            Some(table.range(AddrHash::new(lo)..=AddrHash::new(hi))),
            live.into_iter(),
        )
        .map(|r| {
            let (h, t) = r.unwrap();
            (*h, u32::from(t))
        })
        .collect();
        assert!(merged.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(merged.contains(&(lo + 1, 40_001)));
        assert!(merged.contains(&(hi - 1, 40_002)));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn radix16_and_radix24_roundtrip_and_range() {
        roundtrip_with_bits(16);
        roundtrip_with_bits(24);
    }
}
