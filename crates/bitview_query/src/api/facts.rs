//! The few facts the page of a block, a transaction or an address says in words: stored rows read under one pin, never a
//! history, nor a transaction's inputs.

use bitview_api::AddressChainStats;
use bitview_plugin_pools::pools;
use bitview_primitives::{Address, BlockHash, Height, PoolSlug, Sats, Timestamp, Txid, VSize};
use vecdb::{ReadMode, ReadableVec, VecIndex};

use super::{addr::parse_addr, block::check_height};
use crate::{Error, OptionData, Query, ReadPin, Result};

/// What names a block.
pub enum BlockName {
    Height(Height),
    Hash(BlockHash),
}

pub struct BlockFacts {
    pub height: Height,
    pub time: Timestamp,
    pub tx_count: u32,
    /// Its miner, by the mark it left; `None` for one that left none we know, and on networks without pools.
    pub miner: Option<&'static str>,
    /// What its miner was paid, and the part that is its transactions' fees.
    pub reward: Sats,
    pub fees: Sats,
    /// It lies below the reorg window.
    pub settled: bool,
}

pub enum TxFacts {
    Mined {
        height: Height,
        time: Timestamp,
        outputs: usize,
        paid_out: Sats,
        /// And the size it is paid for. `None` for the block's payment to its miner, which pays none.
        fee: Option<(Sats, VSize)>,
        /// Its block lies below the reorg window.
        settled: bool,
    },
    /// In the mempool.
    Waiting,
    /// Out of the mempool, its place there taken by another.
    Replaced { by: Txid },
    /// Neither in the chain nor in the mempool: this server's node doesn't see it, which says nothing of others'.
    Unseen,
}

/// An address as of the block at `height`.
pub struct AddressFacts {
    pub stats: AddressChainStats,
    pub height: Height,
    pub time: Timestamp,
    /// Its transactions in the mempool, 0 where that can't be told.
    pub waiting: u32,
}

impl Query {
    /// A block that isn't there is one its node has none of either: while this server is behind it, `StateUpdating`.
    pub fn block_facts(&self, name: BlockName) -> Result<BlockFacts> {
        let pin = self.pin_safe_lengths()?;
        let height = match name {
            BlockName::Height(height) => check_height(&pin, height).map(|()| height),
            BlockName::Hash(hash) => self.height_by_hash_at(&hash, &pin),
        }
        .map_err(|error| self.missing_here(error, &pin))?;
        let row = self.plugins().blocks_v1.rows.collect_one(height).data()?;
        let slug = PoolSlug::from(row.pool_slug as u8);
        Ok(BlockFacts {
            height,
            time: Timestamp::from(row.timestamp),
            tx_count: row.tx_count,
            miner: (bitview_plugin_pools::STORAGE.available() && slug != PoolSlug::Unknown).then(|| pools().get(slug).name_at(height)),
            reward: Sats::from(row.reward),
            fees: Sats::from(row.total_fees),
            settled: pin.lengths().is_settled(height),
        })
    }

    pub fn tx_facts(&self, txid: &Txid) -> Result<TxFacts> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let read = self.read_indexer_at(pin);
        let pin = read.pin();
        let (index, height) = match read.resolve_confirmed_position(txid) {
            Ok(position) => position,
            Err(error) if Self::pool_answers(&error, pin) => {
                let view = self.pending_view(mempool.as_deref(), pin)?;
                let error = match view {
                    Some((mempool, view)) if mempool.is_pending(txid, &view)? => return Ok(TxFacts::Waiting),
                    Some((mempool, view)) => match mempool.replacer(txid, &view)? {
                        Some(by) => return Ok(TxFacts::Replaced { by }),
                        None => Self::unanswered(error, &view, txid),
                    },
                    // (No pool, or one that has stalled: it may be waiting.)
                    None => Error::updating(),
                };
                return match self.missing_here(error, pin) {
                    Error::UnknownTxid => Ok(TxFacts::Unseen),
                    error => Err(error),
                };
            }
            Err(error) => return Err(error),
        };
        let lengths = pin.lengths();
        let vecs = self.indexer().vecs();
        let outputs = self.indexer().output_ranges(lengths).get(index).data()?;
        let first = outputs.first.to_usize();
        let values = vecs.outputs.value.collect_range_at(first, first + outputs.len);
        if values.len() != outputs.len {
            return Err(Error::Internal("Incomplete transaction outputs"));
        }
        let is_coinbase = vecs.transactions.first_tx_index.collect_one(height).data()? == index;
        let fee = if is_coinbase {
            None
        } else {
            let fee = self.plugins().transactions.fees.fee.tx.collect_one(index).data()?;
            let vsize = VSize::from(vecs.transactions.weight.collect_one(index).data()?);
            Some((fee, vsize))
        };
        Ok(TxFacts::Mined {
            height,
            time: vecs.blocks.timestamp.collect_one(height).data()?,
            outputs: outputs.len,
            paid_out: values.into_iter().sum(),
            fee,
            settled: lengths.is_settled(height),
        })
    }

    pub fn address_facts(&self, addr: &Address) -> Result<AddressFacts> {
        let bytes = parse_addr(addr)?;
        let mempool = self.mempool();
        let (stats, pin) = self.addr_chain(&bytes, ReadMode::Blocking)?;
        let pending = self.with_pending(mempool.as_deref(), &pin, |mempool, view| mempool.addr_stats(&bytes, view))?;
        Ok(AddressFacts {
            stats,
            waiting: pending.tx_count,
            height: pin.lengths().last_height().data()?,
            time: pin.tip_timestamp(),
        })
    }

    /// The error for something the chain at `pin` doesn't hold: while this server is behind its node, it may be in the
    /// blocks to come.
    fn missing_here(&self, error: Error, pin: &ReadPin) -> Error {
        match error {
            Error::UnknownTxid | Error::NotFound(_) | Error::OutOfRange(_) if self.is_behind(pin.lengths().height) => Error::updating(),
            error => error,
        }
    }
}
