//! A few bytes beside each region, all of them side by side in the small file `tails`.
//!
//! Appending one value to a region touches its last page and its metadata slot, wherever they lie,
//! and a new block appends one value to each of thousands of regions. Kept here instead, at a place
//! the region's number gives ([`slot_at`]), those values share a few pages, and the region's owner
//! moves them into the region once in a while. The file is mapped, so they outlive the process as a
//! region's bytes do.

use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
    path::Path,
    slice,
};

use bitview_exit::Exit;
use memmap2::{MmapOptions, MmapRaw};

use crate::{Error, Result};

use super::{locked_file::open_locked_file, mmap::write_to_mmap};

const SLOT_BYTES: usize = 512;
/// How many regions lie grouped by [`slot_at`]: a quarter fills whole pages of up to 64 KB.
const GROUP_SLOTS: usize = 512;
/// The mark a tail was written at and how many bytes it holds, 8 bytes each.
const HEADER_BYTES: usize = 16;
/// Bytes a region's tail can hold.
pub const TAIL_BYTES: usize = SLOT_BYTES - HEADER_BYTES;
/// Address space for two million regions, mapped once: the file grows inside it, so a reader needs
/// no lock against a mapping that moves.
const RESERVED_BYTES: usize = 1 << 30;

pub(crate) struct Tails {
    file: File,
    mmap: MmapRaw,
}

impl Tails {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let file = open_locked_file(path)?;
        let mmap = MmapOptions::new().len(RESERVED_BYTES).map_raw(&file)?;
        Ok(Self { file, mmap })
    }

    /// Makes room for the tails of `slots` regions, the new ones empty: written, as a part only
    /// lengthened can read as another file's old bytes in a clone (APFS). Callers hold the registry's
    /// write lock.
    pub(crate) fn reserve(&self, slots: usize) -> Result<()> {
        let len = slots.next_multiple_of(GROUP_SLOTS) * SLOT_BYTES;
        if len > RESERVED_BYTES {
            return Err(Error::ReservationExhausted {
                requested: len,
                reserved: RESERVED_BYTES,
            });
        }
        let mut file = &self.file;
        let file_len = file.seek(SeekFrom::End(0))? as usize;
        if file_len < len {
            file.write_all(&vec![0; len - file_len])?;
        }
        Ok(())
    }

    /// The mark and the byte count region `index` last wrote.
    pub(crate) fn header(&self, index: usize) -> (u64, u64) {
        let bytes = self.bytes(slot_at(index), HEADER_BYTES);
        let field = |at: usize| u64::from_le_bytes(*bytes[at..].first_chunk().unwrap());
        (field(0), field(8))
    }

    pub(crate) fn read(&self, index: usize, len: usize) -> &[u8] {
        assert!(len <= TAIL_BYTES);
        self.bytes(slot_at(index) + HEADER_BYTES, len)
    }

    /// Keeps the first `keep` bytes and writes `data` after them, then the header.
    pub(crate) fn write(&self, index: usize, mark: u64, keep: usize, data: &[u8]) {
        debug_assert!(Exit::is_locked(), "rawdb write outside the exit lock");
        let len = keep + data.len();
        assert!(len <= TAIL_BYTES);
        let at = slot_at(index);
        let mut header = [0; HEADER_BYTES];
        header[..8].copy_from_slice(&mark.to_le_bytes());
        header[8..].copy_from_slice(&(len as u64).to_le_bytes());
        // SAFETY: the registry reserved the slot when it numbered the region, and callers hold the
        // region's access exclusively, or the registry while they make it: nobody else has these bytes.
        unsafe {
            write_to_mmap(&self.mmap, at + HEADER_BYTES + keep, data);
            write_to_mmap(&self.mmap, at, &header);
        }
    }

    fn bytes(&self, at: usize, len: usize) -> &[u8] {
        // SAFETY: the slot is reserved, as in `write`, and callers hold the region's access, or the
        // registry while they make it, which keeps its writer out.
        unsafe { slice::from_raw_parts(self.mmap.as_ptr().add(at), len) }
    }
}

/// Where the slot of region `index` starts. A series has four regions in a row and a new block
/// writes to one of them, so each group puts every fourth region side by side.
fn slot_at(index: usize) -> usize {
    let (group, place) = (index / GROUP_SLOTS, index % GROUP_SLOTS);
    (group * GROUP_SLOTS + place % 4 * (GROUP_SLOTS / 4) + place / 4) * SLOT_BYTES
}
