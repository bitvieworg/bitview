use std::{fs::File, ops::Deref, path::PathBuf, sync::Arc};

use arc_swap::{ArcSwap, ArcSwapOption};
use bitcoin::Network;
use bitview_error::Result;
use bitview_rpc::Client;
use bitview_primitives::{BlockHash, Chain};
use parking_lot::Mutex;

use crate::XORBytes;

/// Bounds on open blk-file slots kept, direct-mapped by index (5,881 files on mainnet, 2026-11):
/// sized from `RLIMIT_NOFILE / 2` so a file stays open until one a multiple of `blk_slots` away
/// is read, and a miss replaces one slot. Bounds the descriptors kept, not handles still owned by
/// active readers.
#[cfg(unix)]
const MAX_BLK_SLOTS: usize = 8192;
/// Without a limit to size them from.
const DEFAULT_BLK_SLOTS: usize = 1024;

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
                .clamp(1, MAX_BLK_SLOTS);
        }
    }
    DEFAULT_BLK_SLOTS
}

/// An open blk file and its index.
#[derive(Debug)]
pub struct BlkFile {
    index: u16,
    file: File,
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

/// Where the last block streamed (after a start, the index's last) ends in its blk file: the next
/// blocks are usually appended right after it.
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
        Ok(Self {
            chain: Chain::for_network(network),
            magic: network.magic().to_bytes(),
            xor_bytes: XORBytes::read(&blocks_dir)?.unwrap_or_default(),
            blk_files: ArcSwap::new(empty_slots(blk_slots)),
            blk_slots,
            append_position: Mutex::default(),
            blocks_dir,
            client: client.clone(),
        })
    }

    pub fn append_position(&self) -> Option<AppendPosition> {
        *self.append_position.lock()
    }

    pub fn retain_append_position(&self, position: AppendPosition) {
        *self.append_position.lock() = Some(position);
    }

    /// Forgets the open descriptors raw reads keep, for when the blk files may have been
    /// replaced or written again.
    /// Active readers keep their existing handle; subsequent opens resolve the current path.
    pub fn close_blk_files(&self) {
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
        let file = Arc::new(BlkFile {
            index: blk_index,
            file: File::open(self.blk_path(blk_index))?,
        });
        // Only over the slot this open saw: a racing open keeps its own handle. After a close the
        // slots are new and this lands in the dropped ones, so an open begun before a close never
        // keeps its old inode.
        slot.compare_and_swap(&current, Some(file.clone()));
        Ok(file)
    }
}
