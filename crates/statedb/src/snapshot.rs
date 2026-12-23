use crate::{State, columns::config, util::invalid};
use pco::{
    FULL_BATCH_N,
    standalone::{DecompressorItem, FileDecompressor, simple_compress, simple_decompress_into},
};
use std::{fs::File, io::Result, os::unix::fs::FileExt, sync::Arc};
/// A retained checkpoint: both columns pco-compressed, appended to the retained data.
const PACKED: &[u8; 8] = b"STATEP04";
const HEADER: usize = 72;
pub(crate) const MAX_RECORD: u64 = 2 * 1024 * 1024 * 1024;
const MAX_LEN: usize = 100_000_000;

/// Magic, length, hash, versions, then the length of the compressed sats.
fn header(len: usize, hash: [u8; 32], versions: (u64, u64), sats: usize) -> [u8; HEADER] {
    let mut header = [0; HEADER];
    header[..8].copy_from_slice(PACKED);
    header[8..16].copy_from_slice(&(len as u64).to_le_bytes());
    header[16..48].copy_from_slice(&hash);
    header[48..56].copy_from_slice(&versions.0.to_le_bytes());
    header[56..64].copy_from_slice(&versions.1.to_le_bytes());
    header[64..72].copy_from_slice(&(sats as u64).to_le_bytes());
    header
}
fn word(header: &[u8; HEADER], at: usize) -> u64 {
    u64::from_le_bytes(header[at..at + 8].try_into().unwrap())
}

/// PCO level of retained snapshots: written once per interval and read by every restore, they
/// pack 11% smaller than at the default level and decompress as fast.
pub(crate) const PACKED_LEVEL: usize = 8;

/// A retained checkpoint compressed in memory, ready to append to `data`.
pub(crate) struct Packed {
    pub(crate) len: usize,
    header: [u8; HEADER],
    sats: Vec<u8>,
    counts: Vec<u8>,
}
impl Packed {
    /// Compresses a retained checkpoint's columns at `PACKED_LEVEL`.
    pub(crate) fn encode(
        sats: &[u64],
        counts: &[u64],
        hash: [u8; 32],
        versions: (u64, u64),
    ) -> Result<Self> {
        debug_assert_eq!(sats.len(), counts.len());
        let config = config().with_compression_level(PACKED_LEVEL);
        let pack = |col: &[u64], msg| simple_compress(col, &config).map_err(|_| invalid(msg));
        let len = sats.len();
        let sats = pack(sats, "sats compression failed")?;
        let counts = pack(counts, "counts compression failed")?;
        let bytes = (HEADER + sats.len() + counts.len()) as u64;
        if bytes > MAX_RECORD {
            return Err(invalid("snapshot exceeds page limit"));
        }
        let header = header(len, hash, versions, sats.len());
        Ok(Self {
            len,
            header,
            sats,
            counts,
        })
    }

    /// Appends the compressed checkpoint at `offset`, returning its byte size.
    pub(crate) fn write_at(&self, file: &File, offset: u64) -> Result<u64> {
        file.write_all_at(&self.header, offset)?;
        file.write_all_at(&self.sats, offset + HEADER as u64)?;
        file.write_all_at(
            &self.counts,
            offset + HEADER as u64 + self.sats.len() as u64,
        )?;
        Ok((HEADER + self.sats.len() + self.counts.len()) as u64)
    }
}

enum Body {
    /// A retained checkpoint's payload in the retained data: `bytes` from `offset`, the first
    /// `sats` of them the sats column.
    Packed {
        file: File,
        offset: u64,
        bytes: usize,
        sats: usize,
    },
    /// The producer's state in memory.
    Live(Arc<State>),
}
/// Opening a snapshot reads its identity; reconstruction reads its payload once.
pub(crate) struct Snapshot {
    pub len: usize,
    pub hash: [u8; 32],
    body: Body,
}
impl Snapshot {
    /// The checkpoint stored at `offset`, `None` when other producer versions made it.
    pub fn open(
        file: &File,
        offset: u64,
        bytes: usize,
        versions: (u64, u64),
    ) -> Result<Option<Self>> {
        if bytes < HEADER {
            return Err(invalid("truncated snapshot"));
        }
        let mut header = [0; HEADER];
        file.read_exact_at(&mut header, offset)?;
        if &header[..8] != PACKED {
            return Err(invalid("unsupported snapshot format"));
        }
        if (word(&header, 48), word(&header, 56)) != versions {
            return Ok(None);
        }
        let len = usize::try_from(word(&header, 8))
            .ok()
            .filter(|&len| len <= MAX_LEN)
            .ok_or_else(|| invalid("snapshot exceeds height limit"))?;
        let bytes = bytes - HEADER;
        let sats = usize::try_from(word(&header, 64))
            .ok()
            .filter(|&sats| sats <= bytes)
            .ok_or_else(|| invalid("invalid snapshot sections"))?;
        Ok(Some(Self {
            len,
            hash: header[16..48].try_into().unwrap(),
            body: Body::Packed {
                file: file.try_clone()?,
                offset: offset + HEADER as u64,
                bytes,
                sats,
            },
        }))
    }
    pub fn live(state: Arc<State>) -> Self {
        Self {
            len: state.len(),
            hash: state.hash(),
            body: Body::Live(state),
        }
    }
    pub fn live_state(&self) -> Option<Arc<State>> {
        match &self.body {
            Body::Live(state) => Some(Arc::clone(state)),
            Body::Packed { .. } => None,
        }
    }
    /// The sats and counts of its origins, with room for `len` of them.
    pub fn columns(&self, len: usize) -> Result<(Vec<u64>, Vec<u32>)> {
        let (file, offset, bytes, end) = match &self.body {
            Body::Live(state) => return Ok((state.sats().to_vec(), state.counts().to_vec())),
            Body::Packed { file, offset, bytes, sats } => (file, *offset, *bytes, *sats),
        };
        let room = len.max(self.len);
        let mut bytes = vec![0; bytes];
        file.read_exact_at(&mut bytes, offset)?;
        let mut sats = vec![0u64; room];
        sats.truncate(self.len);
        let progress = simple_decompress_into(&bytes[..end], &mut sats)
            .map_err(|_| invalid("invalid snapshot compression"))?;
        if progress.n_processed != self.len || !progress.finished {
            return Err(invalid("invalid snapshot length"));
        }
        let mut counts = Vec::with_capacity(room);
        decompress_counts(&bytes[end..], self.len, &mut counts)?;
        Ok((sats, counts))
    }
}

/// Rejects a batch of `u64` counts whose bitwise OR exceeds `u32::MAX`.
fn check_counts_u32(or: u64) -> Result<()> {
    if or > u64::from(u32::MAX) {
        return Err(invalid("count overflow"));
    }
    Ok(())
}

/// Decompresses a `u64` PCO stream of `len` counts straight into the empty `counts` through a small stack batch,
/// avoiding a full-length `Vec<u64>` while keeping the `STATEP04` on-disk format unchanged.
fn decompress_counts(input: &[u8], len: usize, counts: &mut Vec<u32>) -> Result<()> {
    let (file, mut src) =
        FileDecompressor::new(input).map_err(|_| invalid("invalid snapshot compression"))?;
    let mut batch = [0u64; FULL_BATCH_N * 4];
    while let DecompressorItem::Chunk(mut chunk) = file
        .chunk_decompressor::<u64, _>(src)
        .map_err(|_| invalid("invalid snapshot compression"))?
    {
        loop {
            let progress = chunk
                .read(&mut batch)
                .map_err(|_| invalid("invalid snapshot compression"))?;
            let slice = &batch[..progress.n_processed];
            if counts.len() + slice.len() > len {
                return Err(invalid("invalid snapshot length"));
            }
            check_counts_u32(slice.iter().fold(0u64, |acc, &c| acc | c))?;
            counts.extend(slice.iter().map(|&c| c as u32));
            if progress.finished {
                break;
            }
        }
        src = chunk.into_src();
    }
    if counts.len() != len {
        return Err(invalid("invalid snapshot length"));
    }
    Ok(())
}
