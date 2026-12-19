use std::{
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
};

use brk_error::{Error, Result};
use brk_exit::Exit;
use brk_store::set_nocache;
use brk_types::{StoreValue, TxIndex, TxidPrefix};

const MAGIC: &[u8; 8] = b"BVTXID01";
const FORMAT_VERSION: u32 = 1;
const HEADER_SIZE: u64 = 32;
/// Mainnet threshold for 24-bit radix buckets (64 MiB offset table, 9 B/entry = 5 B suffix + 4 B tx_index).
pub(crate) const RADIX24_THRESHOLD: usize = 2_000_000;
/// Stack read buffer for one bucket (455 x 9 B; Poisson max on 1.5B txs / 2^24 buckets is ~160 entries).
const STACK_BUCKET_BYTES: usize = 4096;

/// Static radix-bucketed `TxidPrefix -> TxIndex` table for frozen blocks below the reorg window.
///
/// Layout:
/// - `[0..32)`: header (`magic`, `version`, `frozen_tx_end`, `bucket_bits`, `entry_count`, `reserved`).
/// - `[32..data_offset)`: `((1 << bucket_bits) + 1)` little-endian `u32` cumulative entry offsets.
/// - `[data_offset..)`: sorted `(suffix, tx_index_le)` entries, where `suffix` is the remaining
///   `8 - bucket_bits/8` big-endian bytes of `TxidPrefix` (`5 B` for 24-bit buckets -> `9 B/entry`).
///
/// A cold lookup does one 8-byte offset read (from the 64 MiB page-cached offset table) and one
/// single `pread` of ~800 bytes for the entire bucket, followed by binary search on stack bytes.
pub(crate) struct RadixTxid {
    file: File,
    file_len: u64,
    frozen_tx_end: u32,
    bucket_bits: u32,
    entry_count: u32,
    suffix_bytes: usize,
    entry_size: usize,
    data_offset: u64,
}

impl RadixTxid {
    pub(crate) fn path_in(stores_dir: &Path) -> PathBuf {
        stores_dir.join("txid_frozen.bin")
    }

    pub(crate) fn open_if_exists(stores_dir: &Path) -> Result<Option<Self>> {
        let path = Self::path_in(stores_dir);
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
            return Err(Error::InvalidData("txid_frozen.bin header truncated"));
        }
        let mut hdr = [0u8; HEADER_SIZE as usize];
        file.read_exact_at(&mut hdr, 0)?;
        if &hdr[..8] != MAGIC {
            return Err(Error::InvalidData("txid_frozen.bin magic mismatch"));
        }
        let version = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
        if version != FORMAT_VERSION {
            return Err(Error::InvalidData("txid_frozen.bin version mismatch"));
        }
        let frozen_tx_end = u32::from_le_bytes(hdr[12..16].try_into().unwrap());
        let bucket_bits = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
        let entry_count = u32::from_le_bytes(hdr[20..24].try_into().unwrap());
        if bucket_bits != 16 && bucket_bits != 24 {
            return Err(Error::InvalidData("txid_frozen.bin invalid bucket_bits"));
        }
        let suffix_bytes = 8 - (bucket_bits as usize / 8);
        let entry_size = suffix_bytes + 4;
        let num_buckets = 1u64 << bucket_bits;
        let data_offset = HEADER_SIZE + (num_buckets + 1) * 4;
        let expected_len = data_offset + u64::from(entry_count) * (entry_size as u64);
        if file_len != expected_len {
            return Err(Error::InvalidData("txid_frozen.bin length mismatch"));
        }
        Ok(Self {
            file,
            file_len,
            frozen_tx_end,
            bucket_bits,
            entry_count,
            suffix_bytes,
            entry_size,
            data_offset,
        })
    }

    pub(crate) fn frozen_tx_end(&self) -> u32 {
        self.frozen_tx_end
    }

    pub(crate) fn file_len(&self) -> u64 {
        self.file_len
    }

    pub(crate) fn get(&self, prefix: &TxidPrefix) -> Result<Option<TxIndex>> {
        let key = prefix.to_store_bytes();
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
            return Err(Error::InvalidData("txid_frozen.bin corrupt bucket offset"));
        }
        if start == end {
            return Ok(None);
        }

        let count = (end - start) as usize;
        let byte_len = count * self.entry_size;
        let pos = self.data_offset + u64::from(start) * (self.entry_size as u64);

        let mut stack_buf = [0u8; STACK_BUCKET_BYTES];
        let mut heap_buf;
        let slice: &mut [u8] = if byte_len <= STACK_BUCKET_BYTES {
            &mut stack_buf[..byte_len]
        } else {
            heap_buf = vec![0u8; byte_len];
            &mut heap_buf
        };
        self.file.read_exact_at(slice, pos)?;

        Ok(self.binary_search(slice, count, needle))
    }

    fn binary_search(&self, buf: &[u8], count: usize, needle: &[u8]) -> Option<TxIndex> {
        let es = self.entry_size;
        let sb = self.suffix_bytes;
        let mut lo = 0usize;
        let mut hi = count;
        while lo < hi {
            let mid = lo + ((hi - lo) >> 1);
            let off = mid * es;
            match buf[off..off + sb].cmp(needle) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let ti = u32::from_le_bytes(buf[off + sb..off + es].try_into().unwrap());
                    return Some(TxIndex::from(ti));
                }
            }
        }
        None
    }
}

/// Streaming writer that produces `txid_frozen.bin` in one sequential pass from sorted chunks.
pub(crate) struct RadixTxidWriter {
    tmp_path: PathBuf,
    final_path: PathBuf,
    file: File,
    frozen_tx_end: u32,
    bucket_bits: u32,
    shift: u32,
    suffix_start: usize,
    entry_size: usize,
    counts: Vec<u32>,
    entry_count: u32,
    out_buf: Vec<u8>,
    finished: bool,
}

impl RadixTxidWriter {
    pub(crate) fn create(
        stores_dir: &Path,
        frozen_tx_end: u32,
        bucket_bits: u32,
    ) -> io::Result<Self> {
        debug_assert!(bucket_bits == 16 || bucket_bits == 24);
        let final_path = RadixTxid::path_in(stores_dir);
        let tmp_path = stores_dir.join("txid_frozen.bin.tmp");
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        set_nocache(&file);

        let num_buckets = 1usize << bucket_bits;
        let data_offset = HEADER_SIZE + ((num_buckets + 1) as u64) * 4;
        file.seek(SeekFrom::Start(data_offset))?;

        let suffix_start = bucket_bits as usize / 8;
        let suffix_bytes = 8 - suffix_start;
        Ok(Self {
            tmp_path,
            final_path,
            file,
            frozen_tx_end,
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

    /// Appends a strictly ascending slice of `(key_be_u64, tx_index)` entries.
    pub(crate) fn write_sorted_chunk(&mut self, entries: &[(u64, u32)]) -> io::Result<()> {
        const FLUSH_THRESHOLD: usize = 4 * 1024 * 1024;
        let shift = self.shift;
        let suffix_start = self.suffix_start;

        for &(k, ti) in entries {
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
            .checked_add(entries.len() as u32)
            .expect("entry_count fits in u32");
        Ok(())
    }

    pub(crate) fn finish(mut self) -> Result<RadixTxid> {
        debug_assert!(
            Exit::is_locked(),
            "txid_frozen.bin published outside the exit lock"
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

        let mut hdr = [0u8; HEADER_SIZE as usize];
        hdr[..8].copy_from_slice(MAGIC);
        hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&self.frozen_tx_end.to_le_bytes());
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
        // Open without F_NOCACHE so serving lookups populate the OS page cache for the 64 MiB offset table.
        let file = File::open(&self.final_path)?;
        RadixTxid::from_file(file)
    }
}

impl Drop for RadixTxidWriter {
    fn drop(&mut self) {
        if !self.finished {
            let _ = fs::remove_file(&self.tmp_path);
        }
    }
}
