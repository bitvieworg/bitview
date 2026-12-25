use std::slice::from_ref;

use bitview_plugin_outputs::published_spend;
use bitview_plugin_indexer::OutputRange;
use bitview_primitives::{Lengths, TxInIndex};
use bitview_mempool::ReadOnlyState;
use bitview_primitives::{BlockHash, Height, TxIndex, Txid, Vin, Vout};
use bitview_api::TxOutspend;
use serde_json::to_vec;
use vecdb::{ReadableVec, VecIndex};

use crate::{Error, OptionData, Query, ReadPin, RepresentationId, Result, read_sorted};

/// The most outputs one batch of transactions may hold, about 13 MB of answer when all are spent.
/// Fifty of the largest would be 170 MB.
pub const BATCH_OUTSPENDS: usize = 50_000;

impl Query {
    fn outspend(
        &self,
        mempool: Option<&ReadOnlyState>,
        pin: &ReadPin,
        txid: &Txid,
        vout: Vout,
    ) -> Result<TxOutspend> {
        let safe = pin.lengths();
        let outputs = match self.resolve_tx_outputs(txid, pin) {
            Ok(outputs) => outputs,
            Err(error) if Self::pool_answers(&error, pin) => {
                let error = match self.pending_view(mempool, pin)? {
                    Some((mempool, view)) => match mempool.outspend_if_present(txid, vout, &view)? {
                        Some(outspend) => return Ok(outspend),
                        None => Self::unanswered(error, &view, txid),
                    },
                    None => error,
                };
                // An output no known transaction holds is unspent, as Esplora answers.
                return match error {
                    Error::UnknownTxid => Ok(TxOutspend::UNSPENT),
                    error => Err(error),
                };
            }
            Err(error) => return Err(error),
        };
        let Some(txout) = outputs.get(vout) else {
            return Ok(TxOutspend::UNSPENT);
        };
        let output = OutputRange { first: txout, len: 1 };
        let confirmed = self.resolve_outspends(&[output], safe)?.pop().data()?;
        if confirmed.spent {
            return Ok(confirmed);
        }
        // Confirmed spends answer first; the pool, as the pin sees it, adds a pending spend of the
        // rest.
        Ok(match self.pending_view(mempool, pin)? {
            Some((mempool, view)) => mempool.outspend(txid, vout, &view)?,
            None => TxOutspend::UNSPENT,
        })
    }

    /// One outspend, serialized once, with its [`outspends_identity`].
    pub fn outspend_json(
        &self,
        txid: &Txid,
        vout: Vout,
    ) -> Result<(Vec<u8>, RepresentationId, bool)> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let outspend = self.outspend(mempool.as_deref(), &pin, txid, vout)?;
        let bytes = to_vec(&outspend).unwrap();
        let (identity, settled) = outspends_identity(&[from_ref(&outspend)], &bytes, pin.lengths());
        Ok((bytes, identity, settled))
    }

    /// Each transaction's outspends, or why it has none, all read in one batch.
    fn outspends(
        &self,
        mempool: Option<&ReadOnlyState>,
        pin: &ReadPin,
        txids: &[Txid],
    ) -> Result<Vec<Result<Vec<TxOutspend>>>> {
        let outputs = self.resolve_txs_outputs(txids, pin)?;
        let confirmed: Vec<OutputRange> = outputs.iter().flatten().copied().collect();
        let total: usize = confirmed.iter().map(|outputs| outputs.len).sum();
        // (A transaction asked alone is answered whatever its size.)
        if txids.len() > 1 && total > BATCH_OUTSPENDS {
            return Err(Error::LimitExceeded(
                format!(
                    "These transactions have {total} outputs, at most {BATCH_OUTSPENDS} in one \
                     request: ask for fewer, or for one at /api/tx/{{txid}}/outspends"
                )
                .into(),
            ));
        }
        let mut confirmed = self.resolve_outspends(&confirmed, pin.lengths())?.into_iter();
        let answers = txids.iter().zip(outputs).map(|(txid, outputs)| match outputs {
            Ok(outputs) => {
                let mut outspends: Vec<_> = confirmed.by_ref().take(outputs.len).collect();
                // Only what the chain leaves unspent asks the pool.
                if outspends.iter().any(|outspend| !outspend.spent)
                    && let Some((mempool, view)) = self.pending_view(mempool, pin)?
                {
                    mempool.merge_outspends(txid, &mut outspends, &view)?;
                }
                Ok(outspends)
            }
            Err(error) if Self::pool_answers(&error, pin) => {
                let Some((mempool, view)) = self.pending_view(mempool, pin)? else {
                    return Err(error);
                };
                mempool
                    .outspends_if_present(txid, &view)?
                    .ok_or_else(|| Self::unanswered(error, &view, txid))
            }
            Err(error) => Err(error),
        });
        Ok(answers.collect())
    }

    /// A transaction's outspends, serialized once, with their [`outspends_identity`].
    pub fn outspends_json(&self, txid: &Txid) -> Result<(Vec<u8>, RepresentationId, bool)> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let outspends = self
            .outspends(mempool.as_deref(), &pin, from_ref(txid))?
            .pop()
            .data()??;
        let bytes = to_vec(&outspends).unwrap();
        let (identity, settled) = outspends_identity(&[outspends], &bytes, pin.lengths());
        Ok((bytes, identity, settled))
    }

    /// The outspends of several transactions as Esplora answers them, one array each in the order
    /// asked, empty for one unknown or not a txid (`None`); serialized once, with their
    /// [`outspends_identity`].
    pub fn txs_outspends_json(
        &self,
        txids: &[Option<Txid>],
    ) -> Result<(Vec<u8>, RepresentationId, bool)> {
        let (mempool, pin) = self.mempool_then_pin()?;
        let known: Vec<Txid> = txids.iter().flatten().copied().collect();
        let mut answers = self.outspends(mempool.as_deref(), &pin, &known)?.into_iter();
        let each = txids
            .iter()
            .map(|txid| match txid.and_then(|_| answers.next()) {
                None | Some(Err(Error::UnknownTxid)) => Ok(Vec::new()),
                Some(answer) => answer,
            })
            .collect::<Result<Vec<_>>>()?;
        let bytes = to_vec(&each).unwrap();
        let (identity, settled) = outspends_identity(&each, &bytes, pin.lengths());
        Ok((bytes, identity, settled))
    }

    /// Resolve the spend status of each output of `ranges`, one range after the other, as of the
    /// published `bound`: the spend index changes in place, so spends from unpublished inputs read
    /// as unspent. Read each input chunk once in sorted order, retaining output order.
    fn resolve_outspends(
        &self,
        ranges: &[OutputRange],
        bound: Lengths,
    ) -> Result<Vec<TxOutspend>> {
        let indexer = self.indexer();
        let index = &self.plugins().outputs.spent.spending_txin_index;
        let rows = |range: &OutputRange| range.first.to_usize()..range.first.to_usize() + range.len;
        if ranges.len() > 1 {
            let mut outputs: Vec<usize> = ranges.iter().flat_map(rows).collect();
            outputs.sort_unstable();
            index.view().prefetch_all_at(&outputs);
        }
        let output_count = ranges.iter().map(|range| range.len).sum();
        let mut spends = Vec::with_capacity(output_count);
        for range in ranges.iter().map(rows) {
            spends.extend(index.collect_range_at(range.start, range.end));
        }
        if spends.len() < output_count {
            return Err(Error::Internal("data unavailable"));
        }
        let mut requested = Vec::new();
        for (index, raw_spend) in spends.into_iter().enumerate() {
            let Some(txin_index) = published_spend(raw_spend, bound) else {
                continue;
            };
            requested.push((txin_index.to_usize(), index));
        }

        let mut outspends = vec![TxOutspend::UNSPENT; output_count];
        if requested.is_empty() {
            return Ok(outspends);
        }
        if !requested.is_sorted_by_key(|&(input, _)| input) {
            requested.sort_unstable_by_key(|&(input, _)| input);
        }

        // The spends' pages are scattered over years of blocks. Each column's pages are asked for
        // together before any is read, so the device serves them as one batch, not one fault at a
        // time. Round 1: each spending input's transaction, and that transaction's first input.
        let input_txs = &indexer.vecs().inputs.tx_index;
        input_txs.prefetch(requested.iter().map(|&(input, _)| TxInIndex::from(input)));
        let mut input_txs = input_txs.cursor();
        let mut tx_rows = indexer.vecs().transactions.row.cursor();
        // (spender, its first input), in index order
        let mut spenders: Vec<(TxIndex, usize)> = Vec::new();
        // (output, its spender in `spenders`, vin)
        let mut spends = Vec::with_capacity(requested.len());
        for (input, output) in requested {
            let (start, chunk) = input_txs.chunk_at(input).data()?;
            let local = input - start;
            let spending_tx_index = chunk[local];
            if spending_tx_index >= bound.tx_index {
                break;
            }
            let first = match spenders.last() {
                Some(&(spender, first)) if spender == spending_tx_index => first,
                _ => {
                    // A transaction owns a run in the input index. Only a run that starts
                    // before this chunk needs the separate first-input column.
                    let first = if start != 0 && chunk[0] == spending_tx_index {
                        tx_rows
                            .get(spending_tx_index.to_usize())
                            .data()?
                            .first_txin_index
                            .to_usize()
                    } else {
                        start + chunk[..local].partition_point(|&tx| tx < spending_tx_index)
                    };
                    spenders.push((spending_tx_index, first));
                    first
                }
            };
            spends.push((output, spenders.len() - 1, checked_vin(input, first)?));
        }

        // Round 2: each spender's txid, and its block's hash and time.
        let tx_heights = self.plugins().mappings.tx_heights.load();
        let mut tx_heights = tx_heights.cursor();
        let heights = spenders
            .iter()
            .map(|&(spender, _)| tx_heights.get(spender).data())
            .collect::<Result<Vec<Height>>>()?;
        let rows: Vec<usize> = spenders
            .iter()
            .map(|(spender, _)| spender.to_usize())
            .collect();
        let txids = read_sorted(&indexer.vecs().transactions.txid, &rows)?;
        let statuses = self.confirmed_statuses_bounded(&heights, bound)?;
        for (output, spender, vin) in spends {
            outspends[output] = TxOutspend {
                spent: true,
                txid: Some(txids[spender]),
                vin: Some(vin),
                status: Some(statuses[spender].clone()),
            };
        }
        Ok(outspends)
    }
}

fn checked_vin(input: usize, first: usize) -> Result<Vin> {
    input
        .checked_sub(first)
        .filter(|vin| *vin <= usize::from(u16::MAX))
        .map(Vin::from)
        .ok_or(Error::Internal("Invalid spending input position"))
}

/// Unspent outputs have no status, and unconfirmed statuses no block.
fn confirmed_spending_block(outspend: &TxOutspend) -> Option<(BlockHash, Height)> {
    let status = outspend.status.as_ref()?;
    status.block_hash.zip(status.block_height)
}

/// What names transactions' `outspends`, serialized as `bytes` and read at `published`: once every
/// output is spent by a confirmed transaction, the newest spending block, and whether it lies below
/// the reorg window (nothing changes the answer then); until then the exact content, which a spend
/// changes at any time, as does an empty one's transaction, not found yet.
fn outspends_identity(
    outspends: &[impl AsRef<[TxOutspend]>],
    bytes: &[u8],
    published: Lengths,
) -> (RepresentationId, bool) {
    let content = || (RepresentationId::content(bytes), false);
    let mut newest = None;

    for outspends in outspends.iter().map(AsRef::as_ref) {
        if outspends.is_empty() {
            return content();
        }
        for outspend in outspends {
            let Some((hash, height)) = confirmed_spending_block(outspend) else {
                return content();
            };

            // Confirmed spends read under one pin: one block per height.
            if newest.is_none_or(|(_, newest_height)| height > newest_height) {
                newest = Some((hash, height));
            }
        }
    }

    newest.map_or_else(content, |(hash, height)| {
        (RepresentationId::Block(hash), published.is_settled(height))
    })
}
