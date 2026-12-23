use bitview_api::{PatoshiBlocks, PatoshiDay, PatoshiMove, PatoshiValue};
use bitview_plugin_indexer::genesis_output;
use bitview_primitives::{BlockHash, Date, Height, Sats};
use vecdb::{ReadableVec, VecIndex};

use crate::{Error, OptionData, Query, Result, TipPin, read_range, read_sorted};

const ABOUT: &str = "Likely Satoshi's blocks, an estimate: they share one early miner's pattern, which the chain shows. \
    It shows a way of mining, not who mined.";

/// What nearly every one of these blocks mined.
const VALUE: Sats = Sats::FIFTY_BTC;

/// The Patoshi blocks as of a published tip, with what names the answer.
pub struct ResolvedPatoshiBlocks {
    tip: TipPin,
    last_move: BlockHash,
}

impl ResolvedPatoshiBlocks {
    pub fn tip(&self) -> Height {
        self.tip.height
    }

    /// The hash of the last block that spent one of their coins (the first block's before any
    /// did): it commits to every block before it, so to every earlier spend, and the answer
    /// changes with it alone.
    pub fn last_move(&self) -> BlockHash {
        self.last_move
    }
}

impl Query {
    pub fn resolve_patoshi_blocks(&self) -> Result<ResolvedPatoshiBlocks> {
        let tip = self.pin_tip()?;
        let last_move = self.plugins().patoshi.last_outflow_height(tip.height).ok_or_else(|| {
            Error::NotFound("The Patoshi blocks are read on mainnet, once the chain holds block 70,000".into())
        })?;
        let last_move = self.indexer().vecs().blocks.blockhash.collect_one(last_move).data()?;
        Ok(ResolvedPatoshiBlocks { tip, last_move })
    }

    /// `_resolved` holds the pin every read here is under.
    pub fn patoshi_blocks(&self, _resolved: &ResolvedPatoshiBlocks) -> Result<PatoshiBlocks> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let heights = plugins.patoshi.marked_heights();
        let end = heights.last().map_or(0, |last| last + 1);

        // Every one of these coinbases has a single output, the first of its block: read so, they hold
        // `patoshi_supply` to the sat at each of the 981,361 heights there were on 24 December 2026.
        let first_outputs = read_range(&vecs.outputs.first_txout_index, 0..end)?;
        let outputs: Vec<_> = heights.iter().map(|&height| first_outputs[height].to_usize()).collect();
        let values = read_sorted(&vecs.outputs.value, &outputs)?;
        let spent_at = read_sorted(plugins.outputs.spent.spending_txin_height(), &outputs)?;
        let times = read_range(&plugins.mappings.timestamp.monotonic, 0..end)?;

        let mut blocks = PatoshiBlocks {
            about: ABOUT.to_owned(),
            unmoved: Sats::ZERO,
            value: VALUE,
            other_values: Vec::new(),
            days: Vec::new(),
            moved: Vec::new(),
        };
        for ((at, value), moved_height) in heights.into_iter().zip(values).zip(spent_at) {
            let height = Height::from(at);
            let value = value - genesis_output(height).unwrap_or(Sats::ZERO);
            if value != VALUE {
                blocks.other_values.push(PatoshiValue { height, value });
            }
            let date = Date::from(times[at]);
            match blocks.days.last_mut() {
                Some(day) if day.date == date => day.heights.push(height),
                _ => blocks.days.push(PatoshiDay { date, heights: vec![height] }),
            }
            match moved_height {
                None => blocks.unmoved += value,
                Some(moved_height) => blocks.moved.push(PatoshiMove {
                    height,
                    value,
                    moved_height,
                    moved_time: vecs.blocks.timestamp.collect_one(moved_height).data()?,
                }),
            }
        }
        Ok(blocks)
    }
}
