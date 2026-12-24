use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::{TxOutIndex, TypeIndex};
use bitview_api::Utxo;
use bitview_mempool::PendingUtxos;
use bitview_primitives::{Address, BlockHash, Height, OutputType, TxIndex, TxStatus, Txid, Vout};
use vecdb::{ReadMode, VecIndex};

use crate::{Error, OptionData, Query, Result, api::addr::parse_addr, read_sorted};

enum ConfirmedUtxos {
    /// Confirmed count verified from address state with no pending confirmed spends;
    /// scanning `a2u` and reading txids wait until the response body is built.
    Deferred {
        output_type: OutputType,
        type_index: TypeIndex,
        count: usize,
    },
    /// Confirmed outpoints already known (empty, scanned while state lagged, or filtered against
    /// pending spends with txids already read).
    Loaded {
        outpoints: Vec<(TxIndex, Vout)>,
        txids: Option<Vec<Txid>>,
    },
}

/// An owned UTXO selection retaining only rollback protection until consumed.
pub struct ResolvedAddrUtxos {
    pin: SafeLengths,
    /// The confirmed outpoints no pending transaction spends.
    confirmed: ConfirmedUtxos,
    pending: PendingUtxos,
    anchor: BlockHash,
    /// The pending transactions' part ([`bitview_mempool::Spends::token`]).
    token: u64,
}

impl ResolvedAddrUtxos {
    /// Identifies the selection: the last confirmed activity, the address's pending transactions
    /// and what spends its confirmed outputs.
    pub fn representation(&self) -> String {
        format!("{}-{:x}", self.anchor, self.token)
    }
}

impl Query {
    pub fn resolve_addr_utxos(
        &self,
        addr: &Address,
        max_utxos: usize,
    ) -> Result<ResolvedAddrUtxos> {
        let addr = &parse_addr(addr)?;
        // Mempool first, then address state (published with the lengths under its lock), then the
        // pin: matching `Query::addr`, so state and pin are of one publication when their heights
        // agree.
        let mempool = self.mempool();
        let addr_state = self.plugins().addresses.read_state(ReadMode::Blocking);
        let pin = self.pin_safe_lengths()?;
        let lengths = pin.lengths();
        let found = self.find_addr_bytes(addr, &pin, ReadMode::Blocking)?;
        // Read the confirmed count while `addr_state` is held, then drop its lock before the
        // mempool view and the history/`a2u` reads.
        let state_utxo_count = match (found, addr_state) {
            (Some((output_type, type_index)), Some(state))
                if !pin.is_lowered() && state.written() == Some(lengths.height) =>
            {
                Some(state.addr_data(output_type, type_index, ReadMode::Blocking)?.0.utxo_count() as usize)
            }
            _ => None,
        };
        let tip = pin.tip();
        let pending = self.with_pending(mempool.as_deref(), &pin, |mempool, view| {
            mempool.addr_pending_utxos(addr, max_utxos, view)
        })?;
        if pending.created.len() > max_utxos {
            return Err(Error::TooManyUtxos { max: max_utxos });
        }
        let (confirmed, anchor, token) = match found {
            Some((output_type, type_index)) => {
                let last_tx = self
                    .addr_tx_history(output_type, type_index, None, &pin)?
                    .next_back()
                    .transpose()?
                    .ok_or(Error::UnknownAddress)?;
                let height = self.confirmed_status_height_bounded(last_tx, lengths)?;
                // The unspent set as of the pin is unavailable while a lowered publication sits
                // below what the stores hold.
                if pin.is_lowered() {
                    return Err(Error::updating());
                }
                let (confirmed, token) = self.resolve_confirmed_utxos(
                    output_type,
                    type_index,
                    &pin,
                    &pending,
                    max_utxos,
                    state_utxo_count,
                )?;
                (confirmed, self.block_hash_by_height(height, &pin)?, token)
            }
            // Never confirmed: its pending outputs only, as Esplora answers.
            None => (
                ConfirmedUtxos::Loaded {
                    outpoints: Vec::new(),
                    txids: None,
                },
                tip,
                pending.token,
            ),
        };
        Ok(ResolvedAddrUtxos {
            pin: pin.into_inner(),
            confirmed,
            pending,
            anchor,
            token,
        })
    }

    fn resolve_confirmed_utxos(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
        pin: &SafeLengths,
        pending: &PendingUtxos,
        max_utxos: usize,
        state_utxo_count: Option<usize>,
    ) -> Result<(ConfirmedUtxos, u64)> {
        let max_confirmed = max_utxos - pending.created.len();
        let max_spends = pending.max_confirmed_spends();
        if max_spends == 0
            && let Some(utxo_count) = state_utxo_count
        {
            // With no pending confirmed spends, `spends.token()` equals `pending.token` without
            // checking any outpoint's txid. `addresses` excludes the unspendable genesis output,
            // whereas `a2u` includes it; add it back so `count` matches `a2u`.
            let genesis = usize::from(self.genesis_output_of(output_type, type_index)?.is_some());
            let count = utxo_count + genesis;
            if count > max_confirmed {
                return Err(Error::TooManyUtxos { max: max_utxos });
            }
            return Ok((
                ConfirmedUtxos::Deferred {
                    output_type,
                    type_index,
                    count,
                },
                pending.token,
            ));
        }

        // Fast-fail `TooManyUtxos` before touching `txid` when confirmed UTXOs alone exceed
        // `max_confirmed + max_confirmed_spends`.
        let take = max_confirmed.saturating_add(max_spends).saturating_add(1);
        let batch = pin
            .addr_unspent_outpoints(output_type, type_index)
            .ok_or_else(|| Error::updating())?
            .take(take)
            .collect::<bitview_error::Result<Vec<_>>>()?;
        if batch.len() == take {
            return Err(Error::TooManyUtxos { max: max_utxos });
        }
        if max_spends == 0 || batch.is_empty() {
            return Ok((
                ConfirmedUtxos::Loaded {
                    outpoints: batch,
                    txids: None,
                },
                pending.token,
            ));
        }

        let txids = &self.indexer().vecs().transactions.txid;
        let mut spends = pending.spends();
        let mut outpoints = Vec::with_capacity(batch.len());
        let mut kept_txids = Vec::with_capacity(batch.len());
        let rows: Vec<usize> = batch.iter().map(|&(tx, _)| tx.to_usize()).collect();
        let read = read_sorted(txids, &rows)?;
        for ((tx_index, vout), txid) in batch.into_iter().zip(read) {
            if !spends.spent(&txid, vout) {
                outpoints.push((tx_index, vout));
                kept_txids.push(txid);
            }
        }
        if outpoints.len() > max_confirmed {
            return Err(Error::TooManyUtxos { max: max_utxos });
        }
        Ok((
            ConfirmedUtxos::Loaded {
                outpoints,
                txids: Some(kept_txids),
            },
            spends.token(),
        ))
    }

    /// Load the captured selection from its pinned immutable prefix.
    pub fn addr_utxos_resolved(&self, resolved: ResolvedAddrUtxos) -> Result<Vec<Utxo>> {
        let ResolvedAddrUtxos {
            pin,
            confirmed,
            pending,
            ..
        } = resolved;
        let pending_utxos = pending.created.into_iter().map(|(txid, vout, value)| Utxo {
            txid,
            vout,
            status: TxStatus::UNCONFIRMED,
            value,
        });
        let (outpoints, txids) = match confirmed {
            ConfirmedUtxos::Deferred { count: 0, .. } => (Vec::new(), None),
            ConfirmedUtxos::Deferred {
                output_type,
                type_index,
                count,
            } => {
                let batch = pin
                    .addr_unspent_outpoints(output_type, type_index)
                    .ok_or_else(|| Error::updating())?
                    .take(count.saturating_add(1))
                    .collect::<bitview_error::Result<Vec<_>>>()?;
                if batch.len() != count {
                    return Err(Error::Internal(
                        "address state and a2u disagree on UTXO count",
                    ));
                }
                (batch, None)
            }
            ConfirmedUtxos::Loaded { outpoints, txids } => (outpoints, txids),
        };
        if outpoints.is_empty() {
            return Ok(pending_utxos.collect());
        }

        let lengths = pin.lengths();
        let indexer_vecs = self.indexer().vecs();
        let tx_heights = self.plugins().mappings.tx_heights.load();
        let mut tx_heights = tx_heights.cursor();
        let heights = outpoints
            .iter()
            .map(|&(tx, _)| tx_heights.get(tx).data())
            .collect::<Result<Vec<Height>>>()?;
        let ranges = self.indexer().output_ranges(lengths);
        let txs: Vec<TxIndex> = outpoints.iter().map(|&(tx, _)| tx).collect();
        ranges.prefetch_all(&txs);
        self.prefetch_confirmed_statuses(&heights);

        let txids = match txids {
            Some(txids) => txids,
            None => {
                let rows: Vec<usize> = outpoints.iter().map(|&(tx, _)| tx.to_usize()).collect();
                read_sorted(&indexer_vecs.transactions.txid, &rows)?
            }
        };
        let value_rows = outpoints
            .iter()
            .zip(ranges.get_all(&txs))
            .map(|(&(_, vout), outputs)| {
                outputs
                    .and_then(|outputs| outputs.get(vout))
                    .map(TxOutIndex::to_usize)
                    .ok_or(Error::Internal(
                        "UTXO outside transaction output boundaries",
                    ))
            })
            .collect::<Result<Vec<usize>>>()?;
        let statuses = self.confirmed_statuses_bounded(&heights, lengths)?;
        let values = read_sorted(&indexer_vecs.outputs.value, &value_rows)?;

        let confirmed = outpoints.into_iter().zip(txids).zip(values).zip(statuses).map(
            |((((_, vout), txid), value), status)| Utxo {
                txid,
                vout,
                status,
                value,
            },
        );
        Ok(confirmed.chain(pending_utxos).collect())
    }
}
