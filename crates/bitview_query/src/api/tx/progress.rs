use bitview_api::{TxBlock, TxProgress, TxReplacement, TxState};
use bitview_mempool::{ReadOnlyState, Standing};
use bitview_primitives::{FeeRate, Height, Timestamp, TxIndex, Txid};
use vecdb::{ReadableVec, VecIndex};

use super::confirmed::IndexerRead;
use crate::{Error, OptionData, Query, Result};

/// A week of blocks: which waiting payments a block passed over is told from their low ends.
const WEEK: usize = 1_008;

/// Where a transaction stands, the chain asked first.
pub(crate) enum Stands {
    Mined(TxIndex, Height),
    Pool(Standing),
}

impl Stands {
    fn state(&self) -> TxState {
        match self {
            Self::Mined(..) => TxState::Mined,
            Self::Pool(Standing::Waiting) => TxState::Waiting,
            Self::Pool(Standing::Replaced { .. }) => TxState::Replaced,
            Self::Pool(Standing::Dropped) => TxState::Dropped,
            Self::Pool(Standing::Unknown) => TxState::Unknown,
        }
    }
}

impl Query {
    /// Where the payment stands, and whether that is the answer for good. The chain
    /// answers first: a payment mined after all is `mined`, whatever the pool remembers of it.
    pub fn transaction_progress(&self, txid: &Txid) -> Result<(TxProgress, bool)> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let mempool = mempool.as_deref();
        let read = self.read_indexer_at(pin);
        let stands = read.stands(txid, mempool)?;
        let mut progress = TxProgress {
            state: stands.state(),
            first_seen: mempool.and_then(|mempool| mempool.first_seen(txid)),
            position: None,
            minutes: None,
            fee: None,
            vsize: None,
            bump: None,
            block: None,
            replaced_by: None,
        };
        let mut settled = false;
        match stands {
            Stands::Mined(_, height) => {
                let lengths = read.pin().lengths();
                let status = self.confirmed_status_at_bounded(height, lengths)?;
                progress.block = Some(TxBlock {
                    height,
                    hash: status.block_hash.data()?,
                    time: status.block_time.data()?,
                });
                // `first_seen` is still to be forgotten.
                settled = lengths.is_settled(height) && progress.first_seen.is_none();
            }
            Stands::Pool(Standing::Waiting) => {
                if let Some((mempool, view)) = self.pending_view(mempool, read.pin())?
                    && let Some(outlook) = mempool.outlook(txid, &view, &read.week_of_lows()?)?
                {
                    progress.position = Some(outlook.position);
                    progress.minutes = outlook.minutes;
                    progress.fee = Some(outlook.fee);
                    progress.vsize = Some(outlook.vsize);
                    progress.bump = outlook.bump;
                }
            }
            Stands::Pool(Standing::Replaced { by }) => {
                let state = read.stands(&by, mempool)?.state();
                progress.replaced_by = Some(TxReplacement { txid: by, state });
            }
            Stands::Pool(Standing::Dropped | Standing::Unknown) => {}
        }
        Ok((progress, settled))
    }
}

impl IndexerRead<'_> {
    /// `StateUpdating` while the pool can't tell: before its first publication, stalled, or
    /// about to follow a block or a reorg that touches the transaction.
    pub(crate) fn stands(&self, txid: &Txid, mempool: Option<&ReadOnlyState>) -> Result<Stands> {
        let error = match self.resolve_confirmed_position(txid) {
            Ok((index, height)) => return Ok(Stands::Mined(index, height)),
            Err(error) if Query::pool_answers(&error, self.pin()) => error,
            Err(error) => return Err(error),
        };
        if mempool.is_none() {
            return Err(Error::MempoolNotAvailable);
        }
        let Some((mempool, view)) = self.query().pending_view(mempool, self.pin())? else {
            return Err(Error::updating());
        };
        let standing = mempool.standing(txid, &view)?;
        // While a rollback rewrites the chain past the pin, only what waits is sure.
        if !matches!(standing, Standing::Waiting) && !matches!(error, Error::UnknownTxid) {
            return Err(error);
        }
        Ok(Stands::Pool(standing))
    }

    /// The last week's blocks: when each was found, and the low end of what it took. A low under half
    /// of what the block's cheapest tenth paid is a few payments its miner put first at any rate (paid
    /// for elsewhere, or its own), not where the queue was cut: that tenth's rate stands in for it.
    /// After the top of eight jams from 2023 to 2025 one such block passed over up to 110 blocks' worth
    /// of dearer payments, and the price told for an hour was in within it 87% of the time, 92% so.
    /// Ordinary weeks answer the same (19 November to 17 December 2026: 92.9% both ways).
    pub(crate) fn week_of_lows(&self) -> Result<Vec<(Timestamp, FeeRate)>> {
        let end = self.pin().lengths().height.to_usize();
        let start = end.saturating_sub(WEEK);
        let query = self.query();
        let times = query.indexer().vecs().blocks.timestamp.collect_range_at(start, end);
        let rates = &query.plugins().transactions.fees.effective_fee_rate.distribution;
        let lows = rates.min.collect_range_at(start, end);
        let tenths = rates.p10.height.collect_range_at(start, end);
        if [times.len(), lows.len(), tenths.len()] != [end - start; 3] {
            return Err(Error::Internal("Incomplete week of fee rates"));
        }
        let lows = lows.into_iter().zip(tenths).map(|(low, tenth)| {
            let (low, tenth) = (low.or_zero(), tenth.or_zero());
            if low.milli() * 2 < tenth.milli() { tenth } else { low }
        });
        Ok(times.into_iter().zip(lows).collect())
    }
}
