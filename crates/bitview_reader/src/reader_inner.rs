use std::{
    fs::{self, File},
    ops::Deref,
    path::{Path, PathBuf},
    sync::{
        Arc, Once,
        atomic::{AtomicU16, Ordering},
    },
};

use arc_swap::{ArcSwap, ArcSwapOption};
use bitcoin::Network;
use bitview_error::Result;
use bitview_rpc::Client;
use bitview_primitives::{BlockHash, Chain};
use memmap2::Mmap;
use parking_lot::Mutex;
use tracing::warn;

use crate::XORBytes;

/// Bounds on open blk-file slots kept, direct-mapped by index (5,881 files on mainnet, 2026-11):
/// sized from `RLIMIT_NOFILE / 2` so a file stays open until one a multiple of `blk_slots` away
/// is read, and a miss replaces one slot. Bounds the descriptors kept, not handles still owned by
/// active readers.
const MIN_BLK_SLOTS: usize = 1024;
#[cfg(unix)]
const MAX_BLK_SLOTS: usize = 8192;

/// Logs the first mapping that fails: `pread` serves the file, slower.
static MAP_FAILED: Once = Once::new();

fn default_blk_slots() -> usize {
    #[cfg(unix)]
    {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `limit` is a valid out-pointer for `getrlimit`.
        if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) } == 0 {
            if limit.rlim_cur == libc::RLIM_INFINITY {
                return MAX_BLK_SLOTS;
            }
            return usize::try_from(limit.rlim_cur / 2)
                .unwrap_or(MAX_BLK_SLOTS)
                .clamp(MIN_BLK_SLOTS, MAX_BLK_SLOTS);
        }
    }
    MIN_BLK_SLOTS
}

fn scan_max_blk_index(blocks_dir: &Path) -> u16 {
    let Ok(entries) = fs::read_dir(blocks_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            name.to_str()?
                .strip_prefix("blk")?
                .strip_suffix(".dat")?
                .parse::<u16>()
                .ok()
        })
        .max()
        .unwrap_or(0)
}

/// An open blk file, its index, and an optional read-only mapping for finalized files.
#[derive(Debug)]
pub struct BlkFile {
    index: u16,
    file: File,
    mmap: Option<Mmap>,
}

impl BlkFile {
    #[inline]
    pub fn mmap(&self) -> Option<&[u8]> {
        self.mmap.as_deref()
    }
}

impl Deref for BlkFile {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

type BlkSlots = Box<[ArcSwapOption<BlkFile>]>;

fn empty_slots(blk_slots: usize) -> Arc<BlkSlots> {
    Arc::new((0..blk_slots).map(|_| ArcSwapOption::empty()).collect())
}

/// Where the last block streamed ends in its blk file: the next blocks are usually appended
/// right after it.
#[derive(Debug, Clone, Copy)]
pub struct AppendPosition {
    pub hash: BlockHash,
    pub blk_index: u16,
    /// The end of the block's frame: the next frame's start.
    pub end: usize,
}

#[derive(Debug)]
pub struct ReaderInner {
    blk_files: ArcSwap<BlkSlots>,
    blk_slots: usize,
    max_blk_index: AtomicU16,
    append_position: Mutex<Option<AppendPosition>>,
    pub chain: &'static Chain,
    pub magic: [u8; 4],
    pub xor_bytes: XORBytes,
    pub blocks_dir: PathBuf,
    pub client: Client,
}

impl ReaderInner {
    pub fn new(blocks_dir: PathBuf, client: &Client, network: Network) -> Result<Self> {
        let blk_slots = default_blk_slots();
        let max_blk_index = scan_max_blk_index(&blocks_dir);
        Ok(Self {
            chain: Chain::for_network(network),
            magic: network.magic().to_bytes(),
            xor_bytes: XORBytes::read(&blocks_dir)?.unwrap_or_default(),
            blk_files: ArcSwap::new(empty_slots(blk_slots)),
            blk_slots,
            max_blk_index: AtomicU16::new(max_blk_index),
            append_position: Mutex::default(),
            blocks_dir,
            client: client.clone(),
        })
    }

    pub fn append_position(&self) -> Option<AppendPosition> {
        *self.append_position.lock()
    }

    pub fn retain_append_position(&self, position: AppendPosition) {
        self.max_blk_index
            .fetch_max(position.blk_index, Ordering::Relaxed);
        *self.append_position.lock() = Some(position);
    }

    /// Forgets the descriptors and mappings raw reads keep, for when the blk files may have been
    /// replaced or written again.
    /// Active readers keep their existing handle; subsequent opens resolve the current path.
    pub fn close_blk_files(&self) {
        self.max_blk_index
            .store(scan_max_blk_index(&self.blocks_dir), Ordering::Relaxed);
        self.blk_files.store(empty_slots(self.blk_slots));
    }

    pub fn blk_path(&self, blk_index: u16) -> PathBuf {
        self.blocks_dir.join(format!("blk{blk_index:05}.dat"))
    }

    pub fn open_blk(&self, blk_index: u16) -> Result<Arc<BlkFile>> {
        let slots = self.blk_files.load();
        let slot = &slots[usize::from(blk_index) % slots.len()];
        let current = slot.load();
        if let Some(file) = current.as_ref().filter(|file| file.index == blk_index) {
            return Ok(file.clone());
        }
        let mut max_blk = self.max_blk_index.load(Ordering::Relaxed);
        if blk_index > max_blk {
            max_blk = self
                .max_blk_index
                .fetch_max(blk_index, Ordering::Relaxed)
                .max(blk_index);
        }
        let file = File::open(self.blk_path(blk_index))?;
        let mmap = if u32::from(blk_index) + 2 <= u32::from(max_blk) && file.metadata()?.len() > 0 {
            // SAFETY: a running Core only appends to a `.blk` file, and cuts one back to the end of
            // its last block when it moves to the next: no read of a block reaches what such a cut
            // removes. A file this far behind the newest can still grow (Core appends through two
            // cursors while it validates an assumeutxo snapshot): what lies past the mapping is
            // read with `pread`.
            // Back from a crash, Core can write its last files again, shorter: the indexer calls
            // `close_blk_files` before it reads those blocks back. Accepted, as no mapping of a
            // file we don't own avoids it: a request that reads one of them before that call, or
            // a disk that fails under a mapping, ends the process (SIGBUS) where `pread` would
            // give an error.
            match unsafe { Mmap::map(&file) } {
                Ok(mmap) => Some(mmap),
                Err(error) => {
                    MAP_FAILED.call_once(|| {
                        warn!(
                            "Can't map {}, reading block files without mappings where that \
                             fails: {error}",
                            self.blk_path(blk_index).display()
                        );
                    });
                    None
                }
            }
        } else {
            None
        };
        let file = Arc::new(BlkFile {
            index: blk_index,
            file,
            mmap,
        });
        // Only over the slot this open saw: a racing open keeps its own handle. After a close the
        // slots are new and this lands in the dropped ones, so an open begun before a close never
        // keeps its old inode.
        slot.compare_and_swap(&current, Some(file.clone()));
        Ok(file)
    }
}
