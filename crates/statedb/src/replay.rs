use crate::{Creations, Diffs, Spends, history::hash_at};
use std::{io::Result, ops::Range};

/// What a run of blocks changes in the state it is added to, summed per origin without that state:
/// runs read apart, on threads of their own, add up in any order. The sums wrap, as a run may
/// remove more from an origin than it creates there.
pub(crate) struct Changes {
    /// The hash of the block before the run.
    pub parent: [u8; 32],
    /// The hash of the run's last block, `parent` when it has none.
    pub hash: [u8; 32],
    sats: Vec<u64>,
    counts: Vec<u32>,
}
impl Changes {
    /// Reads `blocks`, all below `end` or all from it on, for the state of the first `end` blocks:
    /// those below are applied to an earlier state, those from it on taken back from a later one.
    pub fn read(
        blocks: Range<usize>,
        end: usize,
        spends: &Spends,
        creations: &Creations,
    ) -> Result<Self> {
        let parent = hash_at(blocks.start, spends, creations)?;
        let len = if blocks.is_empty() { 0 } else { end };
        let (mut sats, mut counts) = (vec![0u64; len], vec![0u32; len]);
        let known = (blocks.start > 0).then_some(parent);
        let mut diffs = Diffs::new(blocks.start, known, blocks.end, spends, creations)?;
        for height in blocks {
            let Some(diff) = diffs.advance()? else { break };
            let applied = height < end;
            if applied {
                sats[height] = sats[height].wrapping_add(diff.created.sats);
                counts[height] = counts[height].wrapping_add(diff.created.count as u32);
            }
            for (origin, removed) in diff.removed() {
                let origin = origin as usize;
                if applied {
                    sats[origin] = sats[origin].wrapping_sub(removed.sats);
                    counts[origin] = counts[origin].wrapping_sub(removed.count as u32);
                } else if origin < end {
                    sats[origin] = sats[origin].wrapping_add(removed.sats);
                    counts[origin] = counts[origin].wrapping_add(removed.count as u32);
                }
            }
        }
        Ok(Self {
            parent,
            hash: diffs.hash().unwrap_or(parent),
            sats,
            counts,
        })
    }
    pub fn add_to(&self, sats: &mut [u64], counts: &mut [u32]) {
        for (sats, &change) in sats.iter_mut().zip(&self.sats) {
            *sats = sats.wrapping_add(change);
        }
        for (count, &change) in counts.iter_mut().zip(&self.counts) {
            *count = count.wrapping_add(change);
        }
    }
}
