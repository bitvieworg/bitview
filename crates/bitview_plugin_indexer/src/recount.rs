//! Three columns whose rule was put right after indexes were made with it, at a version of their own: the protocol of
//! an OP_RETURN output, and the transactions with a relative lock by height and by time. An index made before opens with
//! the three empty, and the first update fills them from the node's block files before anything else is worked out.
//! Their length says how far they are: a stop goes on there. Once whole, new blocks add to them as to any column. An
//! index of a later [`VERSION`](crate::VERSION) is made with the right rules, and needs none of this.

use std::{
    sync::atomic::{AtomicU64, AtomicUsize, Ordering},
    time::Instant,
};

use bitcoin::{Block, consensus};
use bitview_error::{Error, Result};
use bitview_plugin::{Step, UpdateContext};
use bitview_primitives::{BlockHash, Count32, Height, OpReturnKind, OutputType, Version};
use bitview_reader::UncachedReader;
use bitview_traversable::Traversable;
use rayon::prelude::*;
use tracing::{info, warn};
use vecdb::{AnyVec, ReadableVec, Stamp, WritableVec};

use crate::{
    Indexer, Vecs,
    processor::{transaction::analysis::scan::relative_locks, txout::op_return},
};

const COLUMNS: [&str; 3] =
    ["op_return_protocol", "relative_height_locktime_tx_count", "relative_time_locktime_tx_count"];

/// Bytes of blocks between two writes: what a stop loses, some 15 s of a hard drive's reading.
const STEP_BYTES: u64 = 2 << 30;

/// Whether a start may find the column of that name shorter than the index.
pub(crate) fn fills(name: &str) -> bool {
    COLUMNS.contains(&name)
}

/// The version of the index's column of that name. The three's is over the index's: raised with the rule of any of
/// them, it empties them alone.
pub(crate) fn version(name: &str, index: Version) -> Version {
    if fills(name) { index + Version::ONE } else { index }
}

/// One block's rows in the three columns.
struct Recounted {
    height: usize,
    protocols: Vec<OpReturnKind>,
    relative_height_locks: u32,
    relative_time_locks: u32,
}

impl Vecs {
    /// How many blocks the three columns hold; none when a write ended between two of them, which starts them again.
    pub(crate) fn recounted(&self) -> usize {
        let counters = &self.transactions.counters;
        let blocks = counters.relative_height_locktime_tx_count.len();
        let whole = counters.relative_time_locktime_tx_count.len() == blocks
            && self.op_return.kind.len() == self.op_returns_before(blocks);
        if whole { blocks } else { 0 }
    }

    /// How many OP_RETURN outputs the first `blocks` blocks hold.
    fn op_returns_before(&self, blocks: usize) -> usize {
        let outputs = &self.op_return;
        outputs.first_index.collect_one_at(blocks).map_or(outputs.to_tx_index.len(), usize::from)
    }
}

impl Indexer {
    /// Fills the three columns up to the index's last block. A block that neither its file nor Bitcoin Core gives ends the
    /// start, as it ends a first sync: every later row would stand beside the wrong block.
    pub(crate) fn recount(&mut self, context: UpdateContext<'_>) -> Result<()> {
        let end = self.vecs.blocks.blockhash.len();
        let mut start = self.vecs.recounted();
        if start == end {
            return Ok(());
        }
        if start == 0 {
            for column in self.vecs.iter_any_stored_mut().filter(|vec| fills(vec.name())) {
                column.any_truncate_if_needed_at(0)?;
            }
        }
        let started = Instant::now();
        info!("Counting OP_RETURN protocols and relative locks again, from block {start} to {}", end - 1);
        let sizes: Vec<u64> =
            self.vecs.blocks.size.collect().into_iter().map(|size| u32::from(size).into()).collect();
        let total: u64 = sizes.iter().sum();
        let read = AtomicU64::new(sizes[..start].iter().sum());
        let moved = AtomicUsize::new(0);

        while start < end {
            context.exit().check()?;
            let mut bytes = 0;
            let step = sizes[start..].iter().take_while(|&&size| { bytes += size; bytes <= STEP_BYTES }).count();
            // (Handed out one by one, so that the disk is asked for neighbours.)
            let mut blocks = (start..start + step)
                .par_bridge()
                .map_init(
                    || self.reader.uncached(),
                    |reader, height| {
                        let block = self.recount_block(reader, height, sizes[height] as usize, &moved)?;
                        let read = read.fetch_add(sizes[height], Ordering::Relaxed) + sizes[height];
                        context.progress().set_step(Step::Recount, read as f32 / total as f32);
                        Ok(block)
                    },
                )
                .collect::<Result<Vec<_>>>()?;
            blocks.par_sort_unstable_by_key(|block| block.height);
            start += step;

            // As many outputs as the index numbered, or every later one's protocol would stand beside another.
            let numbered = self.vecs.op_returns_before(start);
            let _lock = context.exit().lock();
            let counters = &mut self.vecs.transactions.counters;
            let (height_locks, time_locks) =
                (&mut counters.relative_height_locktime_tx_count, &mut counters.relative_time_locktime_tx_count);
            let protocols = &mut self.vecs.op_return.kind;
            for block in blocks {
                height_locks.push(Count32::from(block.relative_height_locks));
                time_locks.push(Count32::from(block.relative_time_locks));
                protocols.push_all(block.protocols.len(), block.protocols.into_iter());
            }
            if protocols.len() != numbered {
                return Err(Error::Internal("Another number of OP_RETURN outputs than indexed"));
            }
            let stamp = Stamp::from(Height::from(start - 1));
            for column in self.vecs.iter_any_stored_mut().filter(|vec| fills(vec.name())) {
                column.stamped_write(stamp)?;
            }
        }
        context.progress().end_step();
        let moved = moved.into_inner();
        if moved > 0 {
            warn!("Blocks no longer at their place in Bitcoin Core's block files, which it gave by their hash: {moved}");
        }
        info!("Counted OP_RETURN protocols and relative locks again in {:.2?}", started.elapsed());
        Ok(())
    }

    /// The rows of the block indexed at `height`: from the node's files, or by its hash from the node, which may have
    /// written it elsewhere since.
    fn recount_block(
        &self,
        reader: &mut UncachedReader,
        height: usize,
        size: usize,
        moved: &AtomicUsize,
    ) -> Result<Recounted> {
        let blocks = &self.vecs.blocks;
        let position = blocks.position.collect_one_at(height).expect("an indexed block");
        let hash = blocks.blockhash.collect_one_at(height).expect("an indexed block");
        let at_its_place = reader
            .read(position, size)
            .ok()
            .and_then(|bytes| consensus::deserialize::<Block>(&bytes).ok())
            .filter(|block| BlockHash::from(block.block_hash()) == hash);
        let block = match at_its_place {
            Some(block) => block,
            None => {
                moved.fetch_add(1, Ordering::Relaxed);
                self.reader.client().get_block(&hash).map_err(|error| {
                    error.context(format!(
                        "Block {height} ({hash}) isn't readable in blk{:05}.dat, and Bitcoin Core can't give it either. \
                         If the disk it keeps its blocks on is fine, start Bitcoin Core once with -reindex, so that it \
                         downloads the block again. Then start Bitview, which goes on where it stopped",
                        position.blk_index()
                    ))
                })?
            }
        };
        let (mut relative_height_locks, mut relative_time_locks) = (0, 0);
        for tx in &block.txdata[1..] {
            let [height, time] = relative_locks(tx);
            relative_height_locks += u32::from(height);
            relative_time_locks += u32::from(time);
        }
        let protocols = (block.txdata.iter().flat_map(|tx| &tx.output))
            .filter(|output| OutputType::from(&output.script_pubkey) == OutputType::OpReturn)
            .map(|output| op_return::analyze(&output.script_pubkey, Height::from(height)).kind)
            .collect();
        Ok(Recounted { height, protocols, relative_height_locks, relative_time_locks })
    }
}
