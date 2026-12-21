#![doc = include_str!("../README.md")]

use std::{
    fs::File,
    io,
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::Arc,
};

pub use bitcoin::Network;
use bitcoin::{BlockHash as BitcoinBlockHash, hashes::Hash};
use brk_error::{Error, Result};
use brk_rpc::{Client, ConnectArgs};
use brk_types::{BlkPosition, BlockHash, Chain, Height, sha256d};
use canonical::CanonicalRange;
use reader_inner::{BlkFile, ReaderInner};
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

/// Maximum byte span served directly from `mmap` without checking page residency first.
/// Larger spans (e.g. full 1–4 MB `/api/block/{hash}/raw` reads) use `pread` when cold so the
/// kernel issues one sequential DMA read instead of dozens of synchronous 16 KiB page faults.
const MMAP_SMALL_READ_MAX: usize = 16 * 1024;

fn mmap_range_ready(mmap: &[u8], offset: usize, len: usize) -> bool {
    offset.checked_add(len).is_some_and(|end| end <= mmap.len())
        && (len <= MMAP_SMALL_READ_MAX || rawdb::is_mapped_range_resident(mmap, offset, len))
}

/// Bitcoin Core blk-file reader. Cheap to clone (`Arc`-backed) and
/// thread-safe.
#[derive(Debug, Clone)]
pub struct Reader(Arc<ReaderInner>);

/// Contiguous buffer of up to `stride` bytes per position from [`Reader::read_raw_prefix_batch`].
pub struct PrefixBatch {
    buf: Vec<u8>,
    lens: Vec<usize>,
    stride: usize,
}

impl PrefixBatch {
    pub fn get(&self, index: usize) -> &[u8] {
        let start = index * self.stride;
        &self.buf[start..start + self.lens[index]]
    }
}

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

    pub fn read_raw_bytes(&self, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let file = self.0.open_blk(position.blk_index())?;
        self.read_raw_in(&file, position, size)
    }

    /// A bulk reader that bypasses the OS page cache (`F_NOCACHE` on macOS) and reuses its last
    /// opened `.blk` handle across reads in the same file.
    pub fn uncached(&self) -> UncachedReader<'_> {
        UncachedReader {
            reader: self,
            cached_file: None,
        }
    }

    /// The bytes at each of `places`, in order. A single item reads directly; a single contiguous
    /// span (e.g. a block's transactions) issues one `pread`; multiple spans are advised together
    /// via `F_RDADVISE` before reading on the caller thread (async kernel queue depth with zero
    /// worker-thread wakeups).
    pub fn read_raw_batch(&self, places: &[(BlkPosition, usize)]) -> Result<Vec<Vec<u8>>> {
        let files = places
            .iter()
            .map(|&(position, _)| self.0.open_blk(position.blk_index()))
            .collect::<Result<Vec<_>>>()?;
        if places.len() <= 1 {
            return places
                .iter()
                .zip(&files)
                .map(|(&(position, size), file)| self.read_raw_in(file, position, size))
                .collect();
        }
        let spans = merge_blk_spans(
            places
                .iter()
                .enumerate()
                .map(|(idx, &(pos, size))| (pos.blk_index(), u64::from(pos.offset()), size, idx)),
        );
        if spans.len() == 1 {
            let (blk_index, start, end, _) = spans[0];
            let span_len = (end - start) as usize;
            if let Some(mmap) = files[0].mmap()
                && let Ok(start_usize) = usize::try_from(start)
                && mmap_range_ready(mmap, start_usize, span_len)
            {
                if span_len <= MMAP_SMALL_READ_MAX {
                    advise_blk_read(&files[0], blk_index, start, span_len);
                }
                return Ok(places
                    .iter()
                    .map(|&(position, size)| {
                        let offset = position.offset() as usize;
                        let mut buf = mmap[offset..offset + size].to_vec();
                        XORIndex::at_offset(offset).bytes(&mut buf, self.0.xor_bytes);
                        buf
                    })
                    .collect());
            }
            let mut bulk = vec![0u8; span_len];
            files[0].read_exact_at(&mut bulk, start)?;
            XORIndex::at_offset(start as usize).bytes(&mut bulk, self.0.xor_bytes);
            return Ok(places
                .iter()
                .map(|&(position, size)| {
                    let rel = (u64::from(position.offset()) - start) as usize;
                    bulk[rel..rel + size].to_vec()
                })
                .collect());
        }
        for (blk_index, start, end, file_idx) in spans {
            advise_blk_read(&files[file_idx], blk_index, start, (end - start) as usize);
        }
        places
            .iter()
            .zip(&files)
            .map(|(&(position, size), file)| self.read_raw_in(file, position, size))
            .collect()
    }

    /// Up to `max_bytes` starting at each of `positions`, in order; a block near EOF yields a
    /// short prefix. Unique blk files are opened once, merged ranges are advised together before
    /// any is read, and offsets within each file are read in ascending order into one flat buffer.
    /// A lone read skips advice.
    pub fn read_raw_prefix_batch(
        &self,
        positions: &[BlkPosition],
        max_bytes: usize,
    ) -> Result<PrefixBatch> {
        let count = positions.len();
        let mut entries: Vec<(BlkPosition, usize)> = positions
            .iter()
            .enumerate()
            .map(|(idx, &position)| (position, idx))
            .collect();
        if count > 1 {
            entries.sort_unstable_by_key(|&(pos, _)| (pos.blk_index(), pos.offset()));
        }

        let mut groups = Vec::new();
        for group in entries.chunk_by(|a, b| a.0.blk_index() == b.0.blk_index()) {
            let blk_index = group[0].0.blk_index();
            let file = self.0.open_blk(blk_index)?;
            if count > 1 {
                advise_sorted_prefixes(&file, blk_index, group, max_bytes);
            }
            groups.push((file, group));
        }

        let mut buf = vec![0u8; count * max_bytes];
        let mut lens = vec![0usize; count];
        for (file, group) in groups {
            for &(pos, orig_idx) in group {
                let dst = &mut buf[orig_idx * max_bytes..(orig_idx + 1) * max_bytes];
                let len = self.read_prefix_in(&file, pos, dst)?;
                lens[orig_idx] = len;
            }
        }
        Ok(PrefixBatch {
            buf,
            lens,
            stride: max_bytes,
        })
    }

    fn read_prefix_in(
        &self,
        file: &BlkFile,
        position: BlkPosition,
        dst: &mut [u8],
    ) -> Result<usize> {
        let offset = position.offset() as usize;
        if let Some(mmap) = file.mmap()
            && offset < mmap.len()
        {
            let avail = (mmap.len() - offset).min(dst.len());
            dst[..avail].copy_from_slice(&mmap[offset..offset + avail]);
            XORIndex::at_offset(offset).bytes(&mut dst[..avail], self.0.xor_bytes);
            return Ok(avail);
        }
        let base = u64::from(position.offset());
        let mut filled = 0usize;
        while filled < dst.len() {
            match file.read_at(&mut dst[filled..], base + filled as u64) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
        XORIndex::at_offset(offset).bytes(&mut dst[..filled], self.0.xor_bytes);
        Ok(filled)
    }

    fn read_raw_in(&self, file: &BlkFile, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let offset = position.offset() as usize;
        if let Some(mmap) = file.mmap()
            && mmap_range_ready(mmap, offset, size)
        {
            let mut buffer = mmap[offset..offset + size].to_vec();
            XORIndex::at_offset(offset).bytes(&mut buffer, self.0.xor_bytes);
            return Ok(buffer);
        }
        self.read_raw_file(file, position, size)
    }

    fn read_raw_file(&self, file: &File, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        let mut buffer = vec![0u8; size];
        file.read_exact_at(&mut buffer, u64::from(position.offset()))?;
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

fn advise_blk_read(file: &BlkFile, blk_index: u16, start: u64, len: usize) {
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

fn advise_sorted_prefixes(
    file: &BlkFile,
    blk_index: u16,
    group: &[(BlkPosition, usize)],
    max_bytes: usize,
) {
    // `posix_fadvise` treats length 0 as "to EOF"; skip advice when nothing is requested.
    if max_bytes == 0 {
        return;
    }
    let mut span: Option<(u64, u64)> = None;
    for &(pos, _) in group {
        let start = u64::from(pos.offset());
        let end = start.saturating_add(max_bytes as u64);
        match span {
            Some((s, e)) if start <= e => span = Some((s, e.max(end))),
            Some((s, e)) => {
                advise_blk_read(file, blk_index, s, (e - s) as usize);
                span = Some((start, end));
            }
            None => span = Some((start, end)),
        }
    }
    if let Some((s, e)) = span {
        advise_blk_read(file, blk_index, s, (e - s) as usize);
    }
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
