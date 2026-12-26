#![doc = include_str!("../README.md")]

use std::{
    fs::File,
    io,
    mem::MaybeUninit,
    ops::{Index, Range},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

pub use bitcoin::Network;
use bitcoin::{BlockHash as BitcoinBlockHash, hashes::Hash};
use bitview_error::{Error, IoAt, Result};
use bitview_rpc::{Client, ConnectArgs};
use bitview_primitives::{BlkPosition, BlockHash, Chain, Height, sha256d};
use canonical::CanonicalRange;
use reader_inner::{AppendPosition, BlkFile, ReaderInner};

mod blk_index_to_blk_path;
mod canonical;
mod parse;
mod pipeline;
mod reader_inner;
mod scan;
mod xor_bytes;

pub(crate) use blk_index_to_blk_path::BlkIndexToBlkPath;
pub use pipeline::BlockReceiver;

pub use xor_bytes::*;

/// Contiguous byte arena returned by [`Reader::read_raw_batch`]: one `Vec<u8>` allocation for
/// the whole batch and zero double-copy when a single contiguous `.blk` span covers all items.
#[derive(Debug, Default)]
pub struct RawBytesBatch {
    buf: Vec<u8>,
    spans: Vec<Range<usize>>,
}

impl RawBytesBatch {
    #[inline]
    pub fn total_bytes(&self) -> usize {
        self.buf.len()
    }

    #[inline]
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &[u8]> + ExactSizeIterator {
        self.spans.iter().map(|span| &self.buf[span.clone()])
    }
}

impl From<Vec<u8>> for RawBytesBatch {
    /// One span of all of `buf`.
    fn from(buf: Vec<u8>) -> Self {
        let spans = std::iter::once(0..buf.len()).collect();
        Self { buf, spans }
    }
}

impl Index<usize> for RawBytesBatch {
    type Output = [u8];

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.buf[self.spans[index].clone()]
    }
}

/// A batch that [`Reader::start_raw_batch`] began: the places read so far are `batch`'s spans.
#[derive(Default)]
#[must_use = "the places after the first are read by `finish`"]
pub struct RawBatchRead<'a> {
    places: &'a [(BlkPosition, usize)],
    /// The file of each place.
    files: Vec<Arc<BlkFile>>,
    xor_bytes: XORBytes,
    batch: RawBytesBatch,
    /// Whether the disk was asked for the places not read yet.
    asked: bool,
}

impl From<RawBytesBatch> for RawBatchRead<'_> {
    /// One with nothing left to read.
    fn from(batch: RawBytesBatch) -> Self {
        Self {
            batch,
            ..Default::default()
        }
    }
}

impl RawBatchRead<'_> {
    pub fn finish(mut self) -> Result<RawBytesBatch> {
        while self.batch.spans.len() < self.places.len() {
            self.read_next()?;
        }
        Ok(self.batch)
    }

    /// Times each read until one is slow, then asks for all the places left, once: bytes already
    /// in memory cost no call but their read.
    fn read_next(&mut self) -> Result<()> {
        /// Between warm 12-thread p99.9 = 13.4 us and cold 1-thread min = 79.5 us on M6.
        const COLD_PREAD_THRESHOLD: Duration = Duration::from_micros(60);
        let i = self.batch.spans.len();
        let (position, size) = self.places[i];
        let left = &self.places[i + 1..];
        let buf = &mut self.batch.buf;
        let at = buf.len();
        let started = (!self.asked && !left.is_empty()).then(Instant::now);
        let bytes = pread_exact_into_uninit(
            &self.files[i],
            u64::from(position.offset()),
            &mut buf.spare_capacity_mut()[..size],
        )?;
        let slow = started.is_some_and(|t| t.elapsed() >= COLD_PREAD_THRESHOLD);
        self.xor_bytes.decode(bytes, position.offset() as usize);
        // SAFETY: `pread_exact_into_uninit` initialized the `size` bytes after `at`.
        unsafe { buf.set_len(at + size) };
        self.batch.spans.push(at..at + size);
        if slow {
            self.asked = true;
            for (_, start, end, k) in merge_blk_spans(left) {
                rawdb::advise_read(&self.files[i + 1 + k], start, (end - start) as usize);
            }
        }
        Ok(())
    }
}

/// Reads XOR-decoded bytes from `.blk` files without polluting the OS page cache (`F_NOCACHE` on
/// macOS; cached elsewhere), keeping the last opened file handle across sequential reads in the
/// same `.blk` file.
#[derive(Debug)]
pub struct UncachedReader<'a> {
    reader: &'a Reader,
    cached_file: Option<(u16, File)>,
}

impl UncachedReader<'_> {
    pub fn read(&mut self, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let file = pipeline::blk_file_past_cache(
            &self.reader.0,
            position.blk_index(),
            &mut self.cached_file,
        )?;
        self.reader.read_raw_file(file, position, size)
    }
}

/// Bitcoin Core blk-file reader. Cheap to clone (`Arc`-backed) and
/// thread-safe.
#[derive(Debug, Clone)]
pub struct Reader(Arc<ReaderInner>);

impl Reader {
    /// Resolve the node's blocks directory using the same network read that sets its magic.
    pub fn connect(connect: &ConnectArgs, client: &Client) -> Result<Self> {
        let network = client.get_network()?;
        let blocks_dir = connect.blocks_dir(Chain::for_network(network))?;
        let is_folder = blocks_dir.try_exists().at(&blocks_dir)? && blocks_dir.is_dir();
        // (With a `blocksdir` of its own, Core still keeps a `blocks` in its data folder, without a block in it.)
        if !is_folder || BlkIndexToBlkPath::scan(&blocks_dir)?.is_empty() {
            return Err(pipeline::not_in(&blocks_dir));
        }
        Self::with_network(blocks_dir, client, network)
    }

    /// Constructs a reader with an already known network, including for offline imports.
    pub fn with_network(blocks_dir: PathBuf, client: &Client, network: Network) -> Result<Self> {
        let inner = ReaderInner::new(blocks_dir, client, network)?;
        inner.chain.activate()?;
        Ok(Self(Arc::new(inner)))
    }

    pub fn chain(&self) -> &'static Chain {
        self.0.chain
    }

    #[inline]
    pub fn client(&self) -> &Client {
        &self.0.client
    }

    #[inline]
    pub fn blocks_dir(&self) -> &Path {
        &self.0.blocks_dir
    }

    #[inline]
    pub fn xor_bytes(&self) -> XORBytes {
        self.0.xor_bytes
    }

    /// Errs when the blocks directory's `xor.dat` is unreadable or malformed, or no longer the
    /// mask this reader decodes with: another node's blocks are behind the path now.
    pub fn check_source(&self) -> Result<()> {
        if XORBytes::read(self.blocks_dir())?.unwrap_or_default() != self.xor_bytes() {
            return Err(Error::Internal(
                "Block source changed after the Reader was created",
            ));
        }
        Ok(())
    }

    /// Errs unless `header`, read at `position`, is the block `expected` at `height`: names both
    /// hashes and the block file.
    pub fn verify_header(
        &self,
        height: Height,
        position: BlkPosition,
        header: &[u8],
        expected: &BlockHash,
    ) -> Result<()> {
        let found = sha256d(header);
        if found == **expected {
            return Ok(());
        }
        let found = BlockHash::from(BitcoinBlockHash::from_byte_array(found));
        let path = self.0.blk_path(position.blk_index());
        Err(io::Error::other(format!(
            "Block header differs from index at height {height}: expected {expected}, found \
             {found}, in {}",
            path.display()
        ))
        .into())
    }

    /// Forgets the open blk files, for when the node may have replaced some: the next read of
    /// each opens the current path.
    pub fn close_blk_files(&self) {
        self.0.close_blk_files();
    }

    pub fn read_raw_bytes(&self, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let file = self.0.open_blk(position.blk_index())?;
        self.read_raw_file(&file, position, size)
    }

    /// A bulk reader that bypasses the OS page cache (`F_NOCACHE` on macOS) and reuses its last
    /// opened `.blk` handle across reads in the same file.
    pub fn uncached(&self) -> UncachedReader<'_> {
        UncachedReader {
            reader: self,
            cached_file: None,
        }
    }

    /// The bytes at each of `places`, in order, packed into one contiguous [`RawBytesBatch`].
    pub fn read_raw_batch(&self, places: &[(BlkPosition, usize)]) -> Result<RawBytesBatch> {
        self.start_raw_batch(places)?.finish()
    }

    /// Reads the first of `places`, or all of them when they lie together, and asks the disk for
    /// the others if that had to wait. The caller reads what else it needs while they arrive, then
    /// calls [`RawBatchRead::finish`].
    pub fn start_raw_batch<'a>(
        &self,
        places: &'a [(BlkPosition, usize)],
    ) -> Result<RawBatchRead<'a>> {
        let files = places
            .iter()
            .map(|&(position, _)| self.0.open_blk(position.blk_index()))
            .collect::<Result<Vec<_>>>()?;
        let mut read = RawBatchRead {
            places,
            files,
            xor_bytes: self.0.xor_bytes,
            ..Default::default()
        };
        if let [(_, start, end, _)] = merge_blk_spans(places)[..] {
            let mut buf = pread_exact_uninit(&read.files[0], start, (end - start) as usize)?;
            self.0.xor_bytes.decode(&mut buf, start as usize);
            let spans = places
                .iter()
                .map(|&(position, size)| {
                    let rel = (u64::from(position.offset()) - start) as usize;
                    rel..rel + size
                })
                .collect();
            read.batch = RawBytesBatch { buf, spans };
        } else if !places.is_empty() {
            let total_len = places
                .iter()
                .try_fold(0usize, |acc, &(_, size)| acc.checked_add(size))
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "batch length overflow")
                })?;
            read.batch.buf.reserve_exact(total_len);
            read.batch.spans.reserve_exact(places.len());
            read.read_next()?;
        }
        Ok(read)
    }

    fn read_raw_file(&self, file: &File, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let mut buffer = pread_exact_uninit(file, u64::from(position.offset()), size)?;
        self.0.xor_bytes.decode(&mut buffer, position.offset() as usize);
        Ok(buffer)
    }

    /// Reads the first block: without it there is nothing to index, and the error says why it isn't there.
    pub fn read_first_block(&self) -> Result<()> {
        self.after(None, Height::ZERO)?.next().transpose().map(|_| ())
    }

    /// Streams every canonical block strictly after `hash` (or from
    /// genesis when `None`) up to the height `end`, the chain tip for a sync.
    pub fn after(&self, hash: Option<BlockHash>, end: Height) -> Result<BlockReceiver> {
        Ok(
            match CanonicalRange::walk(&self.0.client, hash.as_ref(), end)? {
                Some(canonical) => pipeline::spawn(self.0.clone(), canonical),
                None => pipeline::failed(Error::Internal("anchor is no longer on the best chain")),
            },
        )
    }

    /// Looks for the blocks after `hash` right after it first: `len` bytes at `position`, where the
    /// caller has checked it lies.
    pub fn go_on_after(&self, hash: BlockHash, position: BlkPosition, len: usize) {
        self.0.retain_append_position(AppendPosition {
            hash,
            blk_index: position.blk_index(),
            end: position.offset() as usize + len,
        });
    }
}

/// Reads `dst.len()` bytes from `file` at `offset` directly into uninitialized memory so large
/// reads do not zero-fill before `pread` overwrites every byte.
fn pread_exact_into_uninit<'a>(
    file: &File,
    offset: u64,
    dst: &'a mut [MaybeUninit<u8>],
) -> io::Result<&'a mut [u8]> {
    let fd = file.as_raw_fd();
    let size = dst.len();
    let mut done = 0;
    while done < size {
        let pos = u64::try_from(done)
            .ok()
            .and_then(|d| offset.checked_add(d))
            .and_then(|v| libc::off_t::try_from(v).ok())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "pread offset overflow"))?;
        let rem = &mut dst[done..];
        let req = rem.len().min(i32::MAX as usize);
        // SAFETY: `rem` points to `size - done` writable bytes, and `done` only advances by the
        // initialized byte count `pread` wrote (checked against `req`).
        let n = unsafe { libc::pread(fd, rem.as_mut_ptr().cast::<libc::c_void>(), req, pos) };
        if n > 0 {
            let read = n.cast_unsigned();
            if read > req {
                return Err(io::Error::other("pread returned more bytes than requested"));
            }
            done += read;
        } else if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "failed to fill whole buffer",
            ));
        } else {
            let err = io::Error::last_os_error();
            if err.kind() != io::ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }
    // SAFETY: the loop only exits with `done == size`, having written every byte in `dst`.
    Ok(unsafe { std::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u8>(), size) })
}

/// Reads `size` bytes from `file` at `offset` directly into uninitialized capacity so large reads
/// (e.g. 1–4 MB raw blocks) do not zero-fill before `pread` overwrites every byte.
fn pread_exact_uninit(file: &File, offset: u64, size: usize) -> io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(size);
    pread_exact_into_uninit(file, offset, &mut buf.spare_capacity_mut()[..size])?;
    // SAFETY: `pread_exact_into_uninit` initialized every byte in `0..size`.
    unsafe { buf.set_len(size) };
    Ok(buf)
}

/// The stretches `places` cover, in file order: file, start, end and one place in that file.
fn merge_blk_spans(places: &[(BlkPosition, usize)]) -> Vec<(u16, u64, u64, usize)> {
    let mut merged: Vec<(u16, u64, u64, usize)> = places
        .iter()
        .enumerate()
        .map(|(idx, &(position, len))| {
            let start = u64::from(position.offset());
            (position.blk_index(), start, start.saturating_add(len as u64), idx)
        })
        .collect();
    merged.sort_unstable_by_key(|&(blk_index, start, end, _)| (blk_index, start, end));
    let mut out: Vec<(u16, u64, u64, usize)> = Vec::with_capacity(merged.len());
    for (blk_index, start, end, idx) in merged {
        if let Some(last) = out.last_mut()
            && last.0 == blk_index
            && start <= last.2
        {
            last.2 = last.2.max(end);
        } else {
            out.push((blk_index, start, end, idx));
        }
    }
    out
}
