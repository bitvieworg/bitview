use bitview_api::{PatoshiBlocks, PatoshiDay, PatoshiMove, PatoshiValue};
use bitview_plugin_indexer::genesis_output;
use bitview_plugin_patoshi as patoshi;
use bitview_primitives::{BlockHash, Date, Height, Sats, TxOutIndex};
use vecdb::{ReadableVec, VecIndex};

use crate::{Error, OptionData, Query, Result, TipPin, read_range, read_sorted};

const ABOUT: &str = "Likely Satoshi's blocks, an estimate: they share one early miner's pattern, found by \
    Sergio Lerner. The chain shows a way of mining, not who mined.";

/// What nearly every one of these blocks mined.
const VALUE: Sats = Sats::FIFTY_BTC;

/// Blocks read at a time when looking for the last early coin that moved: two weeks of them.
const LOOK_BACK: usize = 2_016;

/// The Patoshi blocks as of a published tip, with what names the answer.
pub struct ResolvedPatoshiBlocks {
    tip: TipPin,
    last_move: BlockHash,
}

impl ResolvedPatoshiBlocks {
    pub fn tip(&self) -> Height {
        self.tip.height
    }

    /// The hash of the last block that spent an output of the early blocks, those below
    /// `patoshi::END`: it commits to every block before it, so to every earlier spend, and the
    /// answer changes with it alone.
    pub fn last_move(&self) -> BlockHash {
        self.last_move
    }
}

impl Query {
    pub fn resolve_patoshi_blocks(&self) -> Result<ResolvedPatoshiBlocks> {
        let tip = self.pin_tip()?;
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        if !plugins.patoshi.is_decided() {
            return Err(Error::NotFound(
                "The Patoshi blocks are read on mainnet, once the chain holds block 70,000".into(),
            ));
        }
        // Looked for from the tip back: some months have none, some days many.
        let later = vecs.outputs.first_txout_index.collect_one_at(patoshi::END).unwrap_or(TxOutIndex::COINBASE);
        let mut end = usize::from(tip.height) + 1;
        let last_move = loop {
            let start = end.saturating_sub(LOOK_BACK);
            let oldest = read_range(plugins.inputs.oldest_spent(), start..end)?;
            if let Some(at) = oldest.iter().rposition(|&output| output < later) {
                break start + at;
            }
            if start == 0 {
                break 0;
            }
            end = start;
        };
        let last_move = vecs.blocks.blockhash.collect_one_at(last_move).data()?;
        Ok(ResolvedPatoshiBlocks { tip, last_move })
    }

    /// `_resolved` holds the pin every read here is under.
    pub fn patoshi_blocks(&self, _resolved: &ResolvedPatoshiBlocks) -> Result<PatoshiBlocks> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let marked = plugins.patoshi.marked_heights();
        let end = marked.last().map_or(0, |last| last + 1);
        // Each of these 54,317 blocks mined a single output, its first (counted on 24 December 2026). Read
        // so, the marked ones hold `patoshi_supply` to the sat at each of the 981,361 heights there were.
        let outputs: Vec<_> = read_range(&vecs.outputs.first_txout_index, 0..end)?
            .into_iter()
            .map(|output| output.to_usize())
            .collect();
        let spent_at = read_sorted(plugins.outputs.spent.spending_txin_height(), &outputs)?;
        let marked_outputs: Vec<_> = marked.iter().map(|&height| outputs[height]).collect();
        let values = read_sorted(&vecs.outputs.value, &marked_outputs)?;
        let times = read_range(&plugins.mappings.timestamp.monotonic, 0..end)?;

        let mut blocks = PatoshiBlocks {
            about: ABOUT.to_owned(),
            unmoved: Sats::ZERO,
            value: VALUE,
            other_values: Vec::new(),
            days: Vec::new(),
            moved: Vec::new(),
            unmarked_blocks: end - marked.len(),
            unmarked_unmoved_blocks: spent_at.iter().filter(|spent| spent.is_none()).count()
                - marked.iter().filter(|&&height| spent_at[height].is_none()).count(),
        };
        for (&at, value) in marked.iter().zip(values) {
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
            match spent_at[at] {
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
