#![doc = include_str!("../README.md")]

use std::{
    fs::File,
    io,
    mem::MaybeUninit,
    ops::{Index, Range},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    sync::Arc,
};

pub use bitcoin::Network;
use bitcoin::{BlockHash as BitcoinBlockHash, hashes::Hash};
use bitview_error::{Error, Result};
use bitview_rpc::{Client, ConnectArgs};
use bitview_primitives::{BlkPosition, BlockHash, Chain, Height, sha256d};
use canonical::CanonicalRange;
use reader_inner::ReaderInner;
use xor_index::XORIndex;

mod blk_index_to_blk_path;
mod canonical;
mod parse;
mod pipeline;
mod reader_inner;
mod scan;
mod xor_bytes;
mod xor_index;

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
        let blk_index = position.blk_index();
        let file = match self.cached_file.take() {
            Some((index, file)) if index == blk_index => file,
            _ => pipeline::open_past_cache(&self.reader.0.blk_path(blk_index))?,
        };
        let (_, file) = self.cached_file.insert((blk_index, file));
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
        if !blocks_dir.is_dir() {
            return Err(Error::NotFound(format!(
                "{} isn't a valid blocks directory; set --blocksdir or --bitcoindir",
                blocks_dir.display()
            )));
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

    /// Advises the kernel to begin reading every merged `.blk` span in `places` concurrently with
    /// other I/O (via `rawdb::should_advise_range`: zero warm `mincore` or duplicate `F_RDADVISE`).
    pub fn advise_raw_batch(&self, places: &[(BlkPosition, usize)]) -> Result<()> {
        if places.is_empty() {
            return Ok(());
        }
        let spans = merge_blk_spans(
            places
                .iter()
                .enumerate()
                .map(|(idx, &(pos, size))| (pos.blk_index(), u64::from(pos.offset()), size, idx)),
        );
        for (blk_index, start, end, _) in spans {
            let file = self.0.open_blk(blk_index)?;
            advise_blk_read(&file, blk_index, start, (end - start) as usize);
        }
        Ok(())
    }

    /// The bytes at each of `places`, in order, packed into one contiguous [`RawBytesBatch`]
    /// arena. A single contiguous span (e.g. a block's transactions) is one `pread` with zero
    /// per-item `Vec<u8>` allocations or double-copies; multiple spans are advised together via
    /// `F_RDADVISE` before reading directly into the shared arena.
    pub fn read_raw_batch(&self, places: &[(BlkPosition, usize)]) -> Result<RawBytesBatch> {
        if places.is_empty() {
            return Ok(RawBytesBatch::default());
        }
        let files = places
            .iter()
            .map(|&(position, _)| self.0.open_blk(position.blk_index()))
            .collect::<Result<Vec<_>>>()?;
        if places.len() == 1 {
            let (position, size) = places[0];
            return Ok(self.read_raw_file(&files[0], position, size)?.into());
        }
        let spans = merge_blk_spans(
            places
                .iter()
                .enumerate()
                .map(|(idx, &(pos, size))| (pos.blk_index(), u64::from(pos.offset()), size, idx)),
        );
        if let [(_, start, end, _)] = spans[..] {
            let span_len = (end - start) as usize;
            let mut buf = pread_exact_uninit(&files[0], start, span_len)?;
            XORIndex::at_offset(start as usize).bytes(&mut buf, self.0.xor_bytes);
            let out_spans = places
                .iter()
                .map(|&(position, size)| {
                    let rel = (u64::from(position.offset()) - start) as usize;
                    rel..rel + size
                })
                .collect();
            return Ok(RawBytesBatch {
                buf,
                spans: out_spans,
            });
        }
        for (blk_index, start, end, file_idx) in spans {
            advise_blk_read(&files[file_idx], blk_index, start, (end - start) as usize);
        }
        let total_len: usize = places
            .iter()
            .try_fold(0usize, |acc, &(_, size)| acc.checked_add(size))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "batch length overflow"))?;
        let mut buf = Vec::with_capacity(total_len);
        let mut out_spans = Vec::with_capacity(places.len());
        let mut cursor = 0usize;
        for (&(position, size), file) in places.iter().zip(&files) {
            let dst = &mut buf.spare_capacity_mut()[cursor..cursor + size];
            self.read_raw_into_uninit(file, position, dst)?;
            out_spans.push(cursor..cursor + size);
            cursor += size;
        }
        // SAFETY: every contiguous slice `[cursor..cursor + size]` covering `0..total_len` was
        // initialized by `read_raw_into_uninit`.
        unsafe { buf.set_len(total_len) };
        Ok(RawBytesBatch {
            buf,
            spans: out_spans,
        })
    }

    fn read_raw_into_uninit(
        &self,
        file: &File,
        position: BlkPosition,
        out: &mut [MaybeUninit<u8>],
    ) -> Result<()> {
        let bytes = pread_exact_into_uninit(file, u64::from(position.offset()), out)?;
        XORIndex::at_offset(position.offset() as usize).bytes(bytes, self.0.xor_bytes);
        Ok(())
    }

    fn read_raw_file(&self, file: &File, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let mut buffer = pread_exact_uninit(file, u64::from(position.offset()), size)?;
        XORIndex::at_offset(position.offset() as usize).bytes(&mut buffer, self.0.xor_bytes);
        Ok(buffer)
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

fn advise_blk_read(file: &File, blk_index: u16, start: u64, len: usize) {
    if len == 0 {
        return;
    }
    const BLK_SPACE_TAG: u64 = 0x626c_6b5f_6669_6c65;
    if let Ok(offset) = usize::try_from(start)
        && !rawdb::should_advise_range(BLK_SPACE_TAG ^ u64::from(blk_index), offset, len)
    {
        return;
    }
    rawdb::advise_read(file, start, len);
}

fn merge_blk_spans(
    spans: impl Iterator<Item = (u16, u64, usize, usize)>,
) -> Vec<(u16, u64, u64, usize)> {
    let mut merged: Vec<(u16, u64, u64, usize)> = spans
        .map(|(blk_index, start, len, idx)| {
            (blk_index, start, start.saturating_add(len as u64), idx)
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
