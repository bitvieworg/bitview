use crate::{ReadPin, block_span, check_bound};
use bitview_plugin_indexer::{
    BlockHint, Indexer, InputRow, RevealedScripts, SafeLengths, script_in_parent,
    spend_reveals_script,
};
use bitview_primitives::{Lengths, TypeIndex};
use bitview_api::BlockTxIndex;
use bitview_reader::RawBytesBatch;
use bitview_primitives::{AddressBytes, BlockHash, Height, OutputType, PrevoutScript, RawPrevout, RawTx, RawTxLayout, Sats, SigOps, SigOps32, TxIndex, TxStatus, Txid, VSize, Vout, Weight, tx_json_capacity, write_confirmed_tx_json};
use vecdb::{ReadableVec, VecIndex};

use super::AdjacentRows;
use crate::{Error, OptionData, Query, ResolvedConfirmedTx, Result, read_sorted};

/// Optional pre-resolved transaction statuses for [`Query::prepare_confirmed_txs_with_statuses`].
pub(crate) enum PreResolvedStatuses {
    /// Resolve heights from `tx_heights` and fetch `blockhash` + `timestamp` in Wave 1.
    Fetch,
    /// Every transaction in the batch shares one already-fetched block status (`/block/txs`).
    Uniform(TxStatus),
    /// Pre-fetched statuses aligned with strictly ascending sorted `TxIndex` order.
    Sorted(Vec<TxStatus>),
}

/// Scalar facts for a confirmed transaction used when enriching unseen RBF roots.
pub(crate) struct TransactionRbfFacts {
    pub fee: Sats,
    pub vsize: VSize,
    pub value: Sats,
    pub rbf: bool,
}

/// Raw transaction size above which reading the stored `transactions.txid` in Wave 2 beats
/// hashing the base serialization via double-SHA256 (`0` extra I/O on ordinary `< 64 KiB` txs).
const STORED_TXID_MIN_BYTES: usize = 64 * 1024;

struct ConfirmedTxBatch {
    sigops: Vec<SigOps32>,
    input_offsets: Vec<(usize, usize)>,
    input_rows: Vec<usize>,
    raw_bytes: RawBytesBatch,
    input_vals: Vec<InputRow>,
    stored_txids: Vec<Option<Txid>>,
}

impl ConfirmedTxBatch {
    fn parse_raw_txs(&self) -> Result<Vec<RawTx<'_>>> {
        let raw_txs = self.raw_bytes.iter();
        let mut parsed = Vec::with_capacity(raw_txs.len());
        for (k, bytes) in raw_txs.enumerate() {
            let raw_tx = RawTx::parse(bytes)
                .ok_or(Error::Internal("Invalid indexed transaction encoding"))?;
            if self.input_offsets[k].1 != raw_tx.vin_count() {
                return Err(Error::Internal(
                    "input count differs from first_txin_index",
                ));
            }
            parsed.push(raw_tx);
        }
        Ok(parsed)
    }
}

/// Loaded and validated confirmed transactions ready for buffered or chunked JSON formatting
/// without holding a storage read guard.
pub(crate) struct PreparedConfirmedTxs {
    sorted: Vec<TxIndex>,
    pos_to_sorted: Vec<usize>,
    /// In `sorted` order.
    statuses: Vec<TxStatus>,
    batch: ConfirmedTxBatch,
    layouts: Vec<RawTxLayout>,
    prevouts: Vec<Option<RawPrevout>>,
}

impl PreparedConfirmedTxs {
    fn estimated_json_bytes(&self) -> usize {
        self.layouts
            .iter()
            .map(|l| tx_json_capacity(l.total_size(), l.vin_count(), l.vout_count()) + 1)
            .sum()
    }

    /// About how long the JSON of the transaction at `pos` in the caller's order is.
    pub(crate) fn tx_json_bytes(&self, pos: usize) -> usize {
        let l = &self.layouts[self.pos_to_sorted[pos]];
        tx_json_capacity(l.total_size(), l.vin_count(), l.vout_count())
    }

    pub(crate) fn working_set_bytes(&self) -> usize {
        let raw = self.batch.raw_bytes.total_bytes();
        let prevouts = self.prevouts.len() * size_of::<Option<RawPrevout>>();
        let inputs = self.batch.input_vals.len() * size_of::<InputRow>();
        raw + prevouts + inputs
    }

    pub(crate) fn len(&self) -> usize {
        self.pos_to_sorted.len()
    }

    /// The JSON of the transaction at `pos` in the caller's order.
    pub(crate) fn write_tx(&self, pos: usize, out: &mut Vec<u8>) {
        let k = self.pos_to_sorted[pos];
        let raw_tx = RawTx::from_layout(&self.batch.raw_bytes[k], self.layouts[k]);
        let txid = self
            .batch
            .stored_txids
            .get(k)
            .copied()
            .flatten()
            .unwrap_or_else(|| raw_tx.txid());
        debug_assert_eq!(txid, raw_tx.txid(), "stored txid matches raw transaction");
        let (at, count) = self.batch.input_offsets[k];
        write_confirmed_tx_json(
            &raw_tx,
            self.sorted[k],
            &txid,
            self.batch.sigops[k],
            &self.statuses[k],
            &self.prevouts[at..at + count],
            out,
        );
    }
}

impl Query {
    pub(crate) fn block_txs_json_at_height(
        &self,
        height: Height,
        tx_range: Option<(usize, usize)>,
        status: Option<TxStatus>,
        start_index: BlockTxIndex,
        count: u32,
        guard: &ReadPin,
    ) -> Result<Vec<u8>> {
        let (first, tx_count) = match tx_range {
            Some(range) => range,
            None => self.block_tx_range(height, guard)?,
        };
        let start: usize = start_index.into();
        if start >= tx_count {
            return Err(Error::OutOfRange(
                "start index past last transaction in block".into(),
            ));
        }
        let count = (count as usize).min(tx_count - start);
        let indices: Vec<TxIndex> = (first + start..first + start + count)
            .map(TxIndex::from)
            .collect();
        let statuses = match status {
            Some(status) => PreResolvedStatuses::Uniform(status),
            None => PreResolvedStatuses::Fetch,
        };
        let mut out = vec![b'['];
        self.write_transactions_json_with_statuses(
            &indices, statuses, None, guard, &mut out, false,
        )?;
        out.push(b']');
        Ok(out)
    }

    /// The txids of the block at `height`, in block order; errors as [`Self::block_tx_range`].
    pub(crate) fn block_txids_by_height(
        &self,
        height: Height,
        tx_range: Option<(usize, usize)>,
        guard: &ReadPin,
    ) -> Result<Vec<Txid>> {
        let (first, tx_count) = match tx_range {
            Some(range) => range,
            None => self.block_tx_range(height, guard)?,
        };
        let txids = self
            .indexer()
            .vecs()
            .transactions
            .txid
            .collect_range_at(first, first + tx_count);
        if txids.len() != tx_count {
            return Err(Error::Internal("Short block txid read"));
        }
        Ok(txids)
    }

    /// The txid at an in-block offset; `OutOfRange` past the block's last transaction, other
    /// errors as [`Self::block_tx_range`].
    pub(crate) fn block_txid_at_index_by_height(
        &self,
        height: Height,
        tx_range: Option<(usize, usize)>,
        index: usize,
        guard: &ReadPin,
    ) -> Result<Txid> {
        let (first, tx_count) = match tx_range {
            Some(range) => range,
            None => self.block_tx_range(height, guard)?,
        };
        if index >= tx_count {
            return Err(Error::OutOfRange("Transaction index out of range".into()));
        }
        self.indexer()
            .vecs()
            .transactions
            .txid
            .collect_one_at(first + index)
            .ok_or(Error::Internal("Block txid missing"))
    }

    /// Scalar facts for a single confirmed transaction (fee, policy-adjusted vsize, total output
    /// value, BIP-125 signaling), read directly from `TxRow`, `InputRow`, and raw `.blk` bytes
    /// without resolving prevout scripts or constructing a `Transaction`.
    pub(crate) fn transaction_rbf_facts(
        &self,
        tx_index: TxIndex,
        guard: &ReadPin,
    ) -> Result<TransactionRbfFacts> {
        let safe = guard.lengths();
        if tx_index >= safe.tx_index {
            return Err(Error::UnknownTxid);
        }
        let (batch, _) = self.load_confirmed_txs(&[tx_index], None, false, false, safe, None)?;
        let parsed = batch.parse_raw_txs()?;
        let raw_tx = parsed[0];
        let value = Sats::from(raw_tx.total_output_value());
        let fee = if raw_tx.is_coinbase() {
            Sats::ZERO
        } else {
            let total_in: u64 = batch.input_vals.iter().map(|r| *r.value).sum();
            Sats::from(
                total_in
                    .checked_sub(raw_tx.total_output_value())
                    .ok_or(Error::Internal("Transaction output exceeds input value"))?,
            )
        };
        let vsize = SigOps::from(batch.sigops[0])
            .adjust_vsize(VSize::from(Weight::from(raw_tx.weight())));
        let rbf = raw_tx.vins().any(|vin| vin.sequence < 0xffff_fffe);
        Ok(TransactionRbfFacts {
            fee,
            vsize,
            value,
            rbf,
        })
    }

    /// The JSON of a confirmed transaction whose `.blk` bytes resolving it read and verified:
    /// its inputs, prevouts and status read under `pin`.
    pub(crate) fn confirmed_tx_json(
        &self,
        tx: ResolvedConfirmedTx,
        bytes: Vec<u8>,
        pin: SafeLengths,
    ) -> Result<Vec<u8>> {
        let (txid, tx_index, height, _) = tx.parts();
        let pin = self.read_pin(pin);
        let (batch, statuses) = self.load_confirmed_txs(
            &[tx_index],
            Some(&[height]),
            true,
            false,
            pin.lengths(),
            Some(RawBytesBatch::from(bytes)),
        )?;
        let raw_tx = batch.parse_raw_txs()?[0];
        let prevouts = resolve_batch_prevouts(self.indexer(), &batch, &[raw_tx], None)?;
        drop(pin);
        let mut out = Vec::new();
        let (at, count) = batch.input_offsets[0];
        write_confirmed_tx_json(
            &raw_tx,
            tx_index,
            &txid,
            batch.sigops[0],
            &statuses[0],
            &prevouts[at..at + count],
            &mut out,
        );
        Ok(out)
    }

    /// Overlaps Wave-1 `TxRow` prefetch with reading confirmed statuses for `indices`, returning
    /// the statuses in sorted `TxIndex` order and the block hash of `indices[0]`.
    pub(crate) fn prefetch_tx_rows_and_statuses(
        &self,
        indices: &[TxIndex],
        safe: Lengths,
    ) -> Result<(Vec<TxStatus>, BlockHash)> {
        debug_assert!(!indices.is_empty());
        let mut sorted = indices.to_vec();
        sorted.sort_unstable();
        let tx_heights = self.plugins().mappings.tx_heights.load();
        let mut tx_heights = tx_heights.cursor();
        let heights = sorted
            .iter()
            .map(|&tx| tx_heights.get(tx).data())
            .collect::<Result<Vec<Height>>>()?;
        let rows: Vec<usize> = sorted.iter().map(|tx| tx.to_usize()).collect();
        let first_input_rows = AdjacentRows::new(&rows, safe.tx_index.to_usize());
        self.indexer()
            .vecs()
            .transactions
            .row
            .prefetch_all_at(first_input_rows.as_slice());
        self.prefetch_confirmed_statuses(&heights);
        let statuses = self.confirmed_statuses_bounded(&heights, safe)?;
        let anchor_k = sorted
            .binary_search(&indices[0])
            .expect("anchor index is in sorted slice");
        let anchor_hash = statuses[anchor_k].block_hash.data()?;
        Ok((statuses, anchor_hash))
    }

    /// Reads `TxRow`, `InputRow`, raw `.blk` bytes, optional stored `txid`s for large
    /// (`>= 64 KiB`) transactions, and optional confirmed statuses for strictly ascending
    /// `sorted` indices within `safe` in two overlapped I/O waves. When `prefetch_unrevealed` is
    /// set, reads `InputRow` first to issue predictive Wave-2 `inputs.type_index` /
    /// `inputs.txout_index` advisories while `.blk` `pread`s run.
    fn load_confirmed_txs(
        &self,
        sorted: &[TxIndex],
        heights: Option<&[Height]>,
        prefetch_unrevealed: bool,
        load_large_txids: bool,
        safe: Lengths,
        raw_bytes: Option<RawBytesBatch>,
    ) -> Result<(ConfirmedTxBatch, Vec<TxStatus>)> {
        let indexer = self.indexer();
        let rows: Vec<usize> = sorted.iter().map(|tx| tx.to_usize()).collect();
        let first_input_rows = AdjacentRows::new(&rows, safe.tx_index.to_usize());

        // Wave 1: advise the single co-located `TxRow` file plus optional confirmed block headers.
        let columns = &indexer.vecs().transactions;
        columns.row.prefetch_all_at(first_input_rows.as_slice());
        if let Some(heights) = heights {
            self.prefetch_confirmed_statuses(heights);
        }

        let fetched_tx_rows = read_sorted(&columns.row, first_input_rows.as_slice())?;
        let statuses = match heights {
            Some(heights) => self.confirmed_statuses_bounded(heights, safe)?,
            None => Vec::new(),
        };

        let first_input_vals: Vec<_> = fetched_tx_rows.iter().map(|r| r.first_txin_index).collect();
        let mut fetched = first_input_rows.as_slice().iter().zip(&fetched_tx_rows);
        let tx_rows: Vec<_> = rows
            .iter()
            .map(|&r| {
                *fetched
                    .find(|&(&q, _)| q == r)
                    .expect("requested row fetched")
                    .1
            })
            .collect();

        let mut input_offsets = Vec::with_capacity(sorted.len());
        let mut input_rows = Vec::new();
        for (first, next) in first_input_rows.spans(&rows, &first_input_vals, safe.txin_index) {
            input_offsets.push((input_rows.len(), next.to_usize() - first.to_usize()));
            input_rows.extend(first.to_usize()..next.to_usize());
        }

        // Wave 2: advise `InputRow` (full range, chunked by vecdb), `.blk` spans, and (only for
        // `>= 64 KiB` txs) stored `transactions.txid`, then read `InputRow` first so predictive
        // Wave-3 `inputs.type_index` advisories overlap with the `.blk` reads.
        let mut large_slots = Vec::new();
        let mut large_rows = Vec::new();
        if load_large_txids {
            for (k, row) in tx_rows.iter().enumerate() {
                if (*row.total_size as usize) >= STORED_TXID_MIN_BYTES {
                    large_slots.push(k);
                    large_rows.push(rows[k]);
                }
            }
            if !large_rows.is_empty() {
                columns.txid.prefetch_all_at(&large_rows);
            }
        }

        let inputs = &indexer.vecs().inputs;
        let places: Vec<_> = tx_rows
            .iter()
            .map(|r| (r.position, *r.total_size as usize))
            .collect();
        inputs.row.prefetch_all_at(&input_rows);
        if raw_bytes.is_none() {
            indexer.advise_tx_bytes_batch(&places)?;
        }

        let input_vals = read_sorted(&inputs.row, &input_rows)?;
        if prefetch_unrevealed {
            let mut unrevealed_rows = Vec::new();
            let mut parent_rows = Vec::new();
            for (&row, &input) in input_rows.iter().zip(&input_vals) {
                // Skip coinbase inputs (`Sats::MAX` sentinel, no prevout to resolve).
                if input.value.is_max() {
                    continue;
                }
                if !spend_reveals_script(input.output_type) {
                    unrevealed_rows.push(row);
                    if script_in_parent(input.output_type) {
                        parent_rows.push(row);
                    }
                }
            }
            if !unrevealed_rows.is_empty() {
                inputs.type_index.prefetch_all_at(&unrevealed_rows);
            }
            if !parent_rows.is_empty() {
                inputs.txout_index.prefetch_all_at(&parent_rows);
            }
        }

        let raw_bytes = match raw_bytes {
            Some(raw_bytes) => raw_bytes,
            None => indexer.read_tx_bytes_batch(&places)?,
        };
        let mut stored_txids = Vec::new();
        if !large_rows.is_empty() {
            let fetched = read_sorted(&columns.txid, &large_rows)?;
            stored_txids.resize(sorted.len(), None);
            for (slot, txid) in large_slots.into_iter().zip(fetched) {
                stored_txids[slot] = Some(txid);
            }
        }
        let sigops = tx_rows.iter().map(|r| r.total_sigop_cost).collect();

        Ok((
            ConfirmedTxBatch {
                sigops,
                input_offsets,
                input_rows,
                raw_bytes,
                input_vals,
                stored_txids,
            },
            statuses,
        ))
    }

    /// Loads and validates confirmed transactions in `indices` order under `guard`, returning an
    /// owned batch detached from storage pins so JSON formatting or streaming cannot pin rollbacks.
    pub(crate) fn prepare_confirmed_txs_with_statuses(
        &self,
        indices: &[TxIndex],
        statuses: PreResolvedStatuses,
        queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
        guard: &ReadPin,
    ) -> Result<Option<PreparedConfirmedTxs>> {
        if indices.is_empty() {
            return Ok(None);
        }
        let safe = guard.lengths();
        if indices.iter().any(|index| *index >= safe.tx_index) {
            return Err(Error::UnknownTxid);
        }

        let len = indices.len();
        let mut order: Vec<usize> = (0..len).collect();
        order.sort_unstable_by_key(|&i| indices[i]);

        let sorted: Vec<TxIndex> = order.iter().map(|&pos| indices[pos]).collect();

        let heights = match statuses {
            PreResolvedStatuses::Fetch => {
                let tx_heights = self.plugins().mappings.tx_heights.load();
                let mut tx_heights = tx_heights.cursor();
                Some(
                    sorted
                        .iter()
                        .map(|&tx| tx_heights.get(tx).data())
                        .collect::<Result<Vec<Height>>>()?,
                )
            }
            _ => None,
        };
        let (batch, fetched) =
            self.load_confirmed_txs(&sorted, heights.as_deref(), true, true, safe, None)?;
        let statuses = match statuses {
            PreResolvedStatuses::Fetch => fetched,
            PreResolvedStatuses::Uniform(status) => vec![status; len],
            PreResolvedStatuses::Sorted(statuses) => statuses,
        };
        let (layouts, prevouts) = {
            let parsed_txs = batch.parse_raw_txs()?;
            let prevouts = resolve_batch_prevouts(self.indexer(), &batch, &parsed_txs, queried_addr)?;
            let layouts = parsed_txs.iter().map(RawTx::layout).collect();
            (layouts, prevouts)
        };

        // Invert `order` to emit in the caller's original `indices` order.
        let mut pos_to_sorted = vec![0usize; len];
        for (k, &pos) in order.iter().enumerate() {
            pos_to_sorted[pos] = k;
        }

        Ok(Some(PreparedConfirmedTxs {
            sorted,
            pos_to_sorted,
            statuses,
            batch,
            layouts,
            prevouts,
        }))
    }

    /// Zero-copy wire-to-JSON streaming directly into `out`, in the caller's `indices` order.
    /// Skips `bitcoin::Transaction` and `bitview_primitives::Transaction` heap AST construction.
    pub(crate) fn write_transactions_json_at_indices(
        &self,
        indices: &[TxIndex],
        guard: &ReadPin,
        out: &mut Vec<u8>,
        leading_comma: bool,
    ) -> Result<()> {
        self.write_transactions_json_with_statuses(
            indices,
            PreResolvedStatuses::Fetch,
            None,
            guard,
            out,
            leading_comma,
        )
    }

    fn write_transactions_json_with_statuses(
        &self,
        indices: &[TxIndex],
        statuses: PreResolvedStatuses,
        queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
        guard: &ReadPin,
        out: &mut Vec<u8>,
        leading_comma: bool,
    ) -> Result<()> {
        if let Some(prepared) =
            self.prepare_confirmed_txs_with_statuses(indices, statuses, queried_addr, guard)?
        {
            out.reserve(prepared.estimated_json_bytes());
            for pos in 0..prepared.len() {
                if leading_comma || pos > 0 {
                    out.push(b',');
                }
                prepared.write_tx(pos, out);
            }
        }
        Ok(())
    }

    /// The block at `height`'s transactions as `(first, count)` in the flat tx vecs, under
    /// `pin`: the published tip block ends at `pin`'s transaction length, never at the writer's
    /// unpublished one. `OutOfRange` past the published tip; `Internal` for boundaries that
    /// are missing, empty or past the published data.
    pub(crate) fn block_tx_range(
        &self,
        height: Height,
        pin: &SafeLengths,
    ) -> Result<(usize, usize)> {
        let safe = pin.lengths();
        check_bound(pin, height, safe.height)?;
        if height >= safe.height {
            return Err(Error::OutOfRange("Block height out of range".into()));
        }
        let txs = block_span(
            &self.indexer().vecs().transactions.first_tx_index,
            height,
            safe,
            safe.tx_index.to_usize(),
        )?;
        let count = Self::block_tx_count(
            TxIndex::from(txs.start),
            TxIndex::from(txs.end),
            safe.tx_index,
        )?;
        Ok((txs.start, count as usize))
    }
}

/// Resolves all prevouts for `parsed_txs` into one flat array using the request-local
/// [`RevealedScripts`] and falling back to [`resolve_unrevealed_prevouts`] (with
/// `queried_addr` short-circuit) for unrevealed types.
fn resolve_batch_prevouts(
    indexer: &Indexer<vecdb::Ro>,
    batch: &ConfirmedTxBatch,
    parsed_txs: &[RawTx<'_>],
    queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
) -> Result<Vec<Option<RawPrevout>>> {
    let mut prevouts: Vec<Option<RawPrevout>> = vec![None; batch.input_rows.len()];
    let mut unrevealed = Vec::new();
    let mut revealed = RevealedScripts::default();
    for (t, raw_tx) in parsed_txs.iter().enumerate() {
        if raw_tx.is_coinbase() {
            continue;
        }
        let at = batch.input_offsets[t].0;
        for (j, (vin, witness)) in raw_tx.vins().zip(raw_tx.witnesses()).enumerate() {
            let k = at + j;
            let input = batch.input_vals[k];
            if let Some(script) = revealed.get(input.output_type, vin.script_sig, witness) {
                prevouts[k] = Some(RawPrevout {
                    script,
                    value: input.value,
                });
            } else {
                unrevealed.push((k, batch.input_rows[k]));
            }
        }
    }

    if !unrevealed.is_empty() {
        resolve_unrevealed_prevouts(
            indexer,
            &unrevealed,
            &batch.input_vals,
            queried_addr,
            &mut prevouts,
        )?;
    }
    Ok(prevouts)
}

/// Resolves unrevealed prevout scripts (P2TR, P2A, P2PK, bare multisig, empty, unknown) in
/// sorted `(output_type, type_index)` order for sequential address-store reads. Inputs matching
/// the exact `(output_type, type_index)` of `queried_addr` short-circuit directly from its
/// already-parsed bytes without reading `addrs.*.bytes`. Their `inputs` rows were advised as
/// their `InputRow`s were read ([`Query::load_confirmed_txs`]).
fn resolve_unrevealed_prevouts(
    indexer: &Indexer<vecdb::Ro>,
    unrevealed: &[(usize, usize)],
    input_vals: &[InputRow],
    queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
    prevouts: &mut [Option<RawPrevout>],
) -> Result<()> {
    let inputs = &indexer.vecs().inputs;
    let rows: Vec<usize> = unrevealed.iter().map(|&(_, row)| row).collect();
    let needs_parent = unrevealed
        .iter()
        .any(|&(slot, _)| script_in_parent(input_vals[slot].output_type));
    let type_indexes = read_sorted(&*inputs.type_index, &rows)?;
    let parent_txouts = if needs_parent {
        read_sorted(&*inputs.txout_index, &rows)?
    } else {
        Vec::new()
    };
    let mut block_hint = BlockHint::default();
    let mut reads: Vec<(usize, Option<(TxIndex, Vout)>, OutputType, TypeIndex, Sats)> =
        Vec::with_capacity(unrevealed.len());
    for (i, &(slot, _)) in unrevealed.iter().enumerate() {
        let input = input_vals[slot];
        let ot = input.output_type;
        let ti = type_indexes[i];
        if let Some((q_ot, q_ti, q_bytes)) = queried_addr
            && ot == q_ot
            && ti == q_ti
        {
            prevouts[slot] = Some(RawPrevout {
                script: PrevoutScript::from_addr_bytes(q_bytes),
                value: input.value,
            });
            continue;
        }
        let parent = if script_in_parent(ot) {
            let outpoint = inputs
                .outpoint
                .resolve_txout_with_hint(parent_txouts[i], &mut block_hint)
                .data()?;
            Some((outpoint.tx_index(), outpoint.vout()))
        } else {
            None
        };
        reads.push((slot, parent, ot, ti, input.value));
    }
    if reads.is_empty() {
        return Ok(());
    }
    reads.sort_unstable_by_key(|&(_, _, output_type, type_index, _)| (output_type, type_index));
    let mut scripts = indexer.output_scripts();
    let script_lookups: Vec<(OutputType, TypeIndex)> = reads
        .iter()
        .map(|&(_, _, output_type, type_index, _)| (output_type, type_index))
        .collect();
    scripts.prefetch(&script_lookups);
    for (slot, parent, output_type, type_index, value) in reads {
        let script = scripts.get(parent, output_type, type_index, value)?;
        prevouts[slot] = Some(RawPrevout { script, value });
    }
    Ok(())
}
