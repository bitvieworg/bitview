use std::{
    cmp::Ordering,
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
};

use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_store::set_nocache;
use memmap2::Mmap;
use vecdb::ReadMode;

pub(super) const RADIX_HEADER_SIZE: u64 = 32;
const FORMAT_VERSION: u32 = 1;
/// Stack read buffer for one bucket (455 x 9 B; Poisson max on 1.5B entries / 2^24 is ~160).
const STACK_BUCKET_BYTES: usize = 4096;

pub(super) struct HeaderErrors {
    pub(super) truncated: &'static str,
    pub(super) magic: &'static str,
    pub(super) version: &'static str,
}

pub(super) struct RadixSpec {
    pub(super) magic: &'static [u8; 8],
    pub(super) label: &'static str,
    pub(super) header_errors: HeaderErrors,
    pub(super) invalid_bucket_bits: &'static str,
    pub(super) length_mismatch: &'static str,
    pub(super) corrupt_bucket_offset: &'static str,
}

pub(super) fn open_if_exists<T>(
    path: &Path,
    from_file: impl FnOnce(File) -> Result<T>,
) -> Result<Option<T>> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    from_file(file).map(Some)
}

pub(super) fn read_checked_header<const N: usize>(
    file: &File,
    magic: &[u8; 8],
    expected_version: u32,
    errors: &HeaderErrors,
) -> Result<(u64, [u8; N])> {
    let file_len = file.metadata()?.len();
    if file_len < N as u64 {
        return Err(Error::InvalidData(errors.truncated));
    }
    let mut hdr = [0u8; N];
    file.read_exact_at(&mut hdr, 0)?;
    if &hdr[..8] != magic {
        return Err(Error::InvalidData(errors.magic));
    }
    let version = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
    if version != expected_version {
        return Err(Error::InvalidData(errors.version));
    }
    Ok((file_len, hdr))
}

/// Static radix-bucketed 8-byte key -> `u32` table shared by `RadixH2i` and `RadixTxid`.
///
/// Layout:
/// - `[0..32)`: header (`magic`, `version`, `frozen_count`, `bucket_bits`, `entry_count`, `reserved`).
/// - `[32..data_offset)`: `((1 << bucket_bits) + 1)` little-endian `u32` cumulative entry offsets.
/// - `[data_offset..)`: sorted `(suffix, value_le)` entries, where `suffix` is the remaining
///   `8 - bucket_bits/8` big-endian bytes of the 8-byte key (`5 B` for 24-bit -> `9 B/entry`).
pub(super) struct RadixTable {
    file: File,
    /// The same bytes, for [`ReadMode::Resident`] only: block indexing looks up cold keys on every
    /// core, and their page faults on one mapping took twice as long as `pread`.
    mmap: Mmap,
    file_len: u64,
    frozen_count: u32,
    bucket_bits: u32,
    entry_count: u32,
    suffix_bytes: usize,
    entry_size: usize,
    data_offset: u64,
    spec: &'static RadixSpec,
}

impl RadixTable {
    pub(super) fn open_if_exists(path: &Path, spec: &'static RadixSpec) -> Result<Option<Self>> {
        open_if_exists(path, |file| Self::from_file(file, spec))
    }

    fn from_file(file: File, spec: &'static RadixSpec) -> Result<Self> {
        let (file_len, hdr) = read_checked_header::<{ RADIX_HEADER_SIZE as usize }>(
            &file,
            spec.magic,
            FORMAT_VERSION,
            &spec.header_errors,
        )?;
        let frozen_count = u32::from_le_bytes(hdr[12..16].try_into().unwrap());
        let bucket_bits = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
        let entry_count = u32::from_le_bytes(hdr[20..24].try_into().unwrap());
        if bucket_bits != 16 && bucket_bits != 24 {
            return Err(Error::InvalidData(spec.invalid_bucket_bits));
        }
        let suffix_bytes = 8 - (bucket_bits as usize / 8);
        let entry_size = suffix_bytes + 4;
        let num_buckets = 1u64 << bucket_bits;
        let data_offset = RADIX_HEADER_SIZE + (num_buckets + 1) * 4;
        let expected_len = data_offset + u64::from(entry_count) * (entry_size as u64);
        if file_len != expected_len {
            return Err(Error::InvalidData(spec.length_mismatch));
        }
        // SAFETY: the file is written to a `.tmp` path and renamed into place; a replacement is a
        // new inode, so a mapped file is never changed or truncated.
        let mmap = unsafe { Mmap::map(&file)? };
        Ok(Self {
            file,
            mmap,
            file_len,
            frozen_count,
            bucket_bits,
            entry_count,
            suffix_bytes,
            entry_size,
            data_offset,
            spec,
        })
    }

    #[inline]
    pub(super) fn frozen_count(&self) -> u32 {
        self.frozen_count
    }

    #[inline]
    pub(super) fn file_len(&self) -> u64 {
        self.file_len
    }

    #[inline]
    pub(super) fn file(&self) -> &File {
        &self.file
    }

    #[inline]
    pub(super) fn bucket_bits(&self) -> u32 {
        self.bucket_bits
    }

    #[inline]
    pub(super) fn entry_count(&self) -> u32 {
        self.entry_count
    }

    #[inline]
    pub(super) fn suffix_bytes(&self) -> usize {
        self.suffix_bytes
    }

    #[inline]
    pub(super) fn entry_size(&self) -> usize {
        self.entry_size
    }

    #[inline]
    pub(super) fn data_offset(&self) -> u64 {
        self.data_offset
    }

    #[inline]
    fn read_at(&self, buf: &mut [u8], pos: u64, mode: ReadMode) -> Result<()> {
        if mode == ReadMode::Blocking {
            return Ok(self.file.read_exact_at(buf, pos)?);
        }
        let pos = pos as usize;
        mode.ready(|| rawdb::is_mapped_range_resident(&self.mmap, pos, buf.len()))?;
        buf.copy_from_slice(&self.mmap[pos..pos + buf.len()]);
        Ok(())
    }

    #[inline]
    pub(super) fn get(&self, key: [u8; 8], mode: ReadMode) -> Result<Option<u32>> {
        let (bucket, needle) = if self.bucket_bits == 24 {
            let b = ((key[0] as usize) << 16) | ((key[1] as usize) << 8) | (key[2] as usize);
            (b, &key[3..8])
        } else {
            let b = ((key[0] as usize) << 8) | (key[1] as usize);
            (b, &key[2..8])
        };

        let mut off_buf = [0u8; 8];
        self.read_at(&mut off_buf, RADIX_HEADER_SIZE + (bucket as u64) * 4, mode)?;
        let start = u32::from_le_bytes(off_buf[0..4].try_into().unwrap());
        let end = u32::from_le_bytes(off_buf[4..8].try_into().unwrap());
        if start > end || end > self.entry_count {
            return Err(Error::InvalidData(self.spec.corrupt_bucket_offset));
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
        self.read_at(slice, read_pos, mode)?;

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
                    let val = u32::from_le_bytes(slice[off + sb..off + es].try_into().unwrap());
                    return Ok(Some(val));
                }
            }
        }
        Ok(None)
    }
}

/// Streaming sequential writer for a [`RadixTable`].
pub(super) struct RadixWriter {
    tmp_path: PathBuf,
    final_path: PathBuf,
    file: File,
    spec: &'static RadixSpec,
    frozen_count: u32,
    bucket_bits: u32,
    shift: u32,
    suffix_start: usize,
    entry_size: usize,
    counts: Vec<u32>,
    entry_count: u32,
    out_buf: Vec<u8>,
    finished: bool,
}

impl RadixWriter {
    pub(super) fn create(
        final_path: PathBuf,
        frozen_count: u32,
        bucket_bits: u32,
        spec: &'static RadixSpec,
    ) -> io::Result<Self> {
        debug_assert!(bucket_bits == 16 || bucket_bits == 24);
        let mut tmp_os = final_path.as_os_str().to_os_string();
        tmp_os.push(".tmp");
        let tmp_path = PathBuf::from(tmp_os);

        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        set_nocache(&file);

        let num_buckets = 1usize << bucket_bits;
        let data_offset = RADIX_HEADER_SIZE + ((num_buckets as u64) + 1) * 4;
        file.seek(SeekFrom::Start(data_offset))?;

        let suffix_start = (bucket_bits / 8) as usize;
        let suffix_bytes = 8 - suffix_start;
        Ok(Self {
            tmp_path,
            final_path,
            file,
            spec,
            frozen_count,
            bucket_bits,
            shift: 64 - bucket_bits,
            suffix_start,
            entry_size: suffix_bytes + 4,
            counts: vec![0u32; num_buckets + 1],
            entry_count: 0,
            out_buf: Vec::with_capacity(4 * 1024 * 1024),
            finished: false,
        })
    }

    #[inline]
    pub(super) fn write_sorted_chunk(
        &mut self,
        entries: impl ExactSizeIterator<Item = (u64, u32)>,
    ) -> io::Result<()> {
        const FLUSH_THRESHOLD: usize = 4 * 1024 * 1024 - 16;
        let count = entries.len();
        let shift = self.shift;
        let suffix_start = self.suffix_start;
        for (k, val) in entries {
            let bucket = (k >> shift) as usize;
            self.counts[bucket + 1] += 1;
            let kbytes = k.to_be_bytes();
            self.out_buf.extend_from_slice(&kbytes[suffix_start..8]);
            self.out_buf.extend_from_slice(&val.to_le_bytes());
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

    pub(super) fn finish(mut self) -> Result<RadixTable> {
        debug_assert!(
            Exit::is_locked(),
            "{} published outside the exit lock",
            self.spec.label
        );
        if !self.out_buf.is_empty() {
            self.file.write_all(&self.out_buf)?;
            self.out_buf.clear();
        }

        // Convert bucket counts in-place into cumulative entry offsets.
        let mut acc = 0u32;
        for slot in &mut self.counts {
            acc += *slot;
            *slot = acc;
        }
        debug_assert_eq!(acc, self.entry_count);

        let mut hdr = [0u8; RADIX_HEADER_SIZE as usize];
        hdr[..8].copy_from_slice(self.spec.magic);
        hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&self.frozen_count.to_le_bytes());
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
        let expected_len = RADIX_HEADER_SIZE
            + (self.counts.len() as u64) * 4
            + u64::from(self.entry_count) * (self.entry_size as u64);
        debug_assert_eq!(self.file.metadata()?.len(), expected_len);
        fs::rename(&self.tmp_path, &self.final_path)?;
        self.finished = true;
        // Open without F_NOCACHE so serving lookups populate the OS page cache for the offset table.
        let file = File::open(&self.final_path)?;
        RadixTable::from_file(file, self.spec)
    }
}

impl Drop for RadixWriter {
    fn drop(&mut self) {
        if !self.finished {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}
