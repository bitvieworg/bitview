use crate::{ReadPin, block_span, check_bound};
use bitview_plugin_indexer::{
    BlockHint, Indexer, InputRow, RevealedScripts, SafeLengths, script_in_parent,
};
use bitview_primitives::{Lengths, TypeIndex};
use bitview_api::BlockTxIndex;
use bitview_primitives::{Height, OutputType, RawPrevout, RawTx, RawTxLayout, Sats, SigOps, SigOps32, TxIndex, TxStatus, Txid, VSize, Vout, Weight, tx_json_capacity, write_confirmed_tx_json};
use vecdb::{ReadableVec, VecIndex};

use super::AdjacentRows;
use crate::{Error, OptionData, Query, Result, read_sorted};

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
    raw_bytes: Vec<Vec<u8>>,
    input_vals: Vec<InputRow>,
    stored_txids: Vec<Option<Txid>>,
}

impl ConfirmedTxBatch {
    fn parse_raw_txs(&self) -> Result<Vec<RawTx<'_>>> {
        let mut parsed = Vec::with_capacity(self.raw_bytes.len());
        for (k, bytes) in self.raw_bytes.iter().enumerate() {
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
        let raw: usize = self.batch.raw_bytes.iter().map(Vec::len).sum();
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
        start_index: BlockTxIndex,
        count: u32,
        guard: &ReadPin,
    ) -> Result<Vec<u8>> {
        let (first, tx_count) = self.block_tx_range(height, guard)?;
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
        let mut out = vec![b'['];
        self.write_transactions_json_at_indices(&indices, guard, &mut out, false)?;
        out.push(b']');
        Ok(out)
    }
    /// The txids of the block at `height`, in block order; errors as [`Self::block_tx_range`].
    pub(crate) fn block_txids_by_height(
        &self,
        height: Height,
        guard: &ReadPin,
    ) -> Result<Vec<Txid>> {
        let (first, tx_count) = self.block_tx_range(height, guard)?;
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
        index: usize,
        guard: &ReadPin,
    ) -> Result<Txid> {
        let (first, tx_count) = self.block_tx_range(height, guard)?;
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
        let (batch, _) = self.load_confirmed_txs(&[tx_index], None, false, safe)?;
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

    pub(crate) fn transaction_json_by_index(
        &self,
        tx_index: TxIndex,
        guard: &ReadPin,
    ) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.write_transactions_json_at_indices(&[tx_index], guard, &mut out, false)?;
        Ok(out)
    }

    /// Reads `TxRow`, raw `.blk` bytes, `InputRow`, optional stored `txid`s for large (`>= 64 KiB`)
    /// transactions, and optional confirmed statuses for strictly ascending `sorted` indices within
    /// `safe` in two overlapped I/O waves.
    fn load_confirmed_txs(
        &self,
        sorted: &[TxIndex],
        heights: Option<&[Height]>,
        load_large_txids: bool,
        safe: Lengths,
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

        // Wave 2: advise `InputRow` and (only for `>= 64 KiB` txs) stored `transactions.txid`
        // concurrently with raw `.blk` reads.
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
        let prefetch_end = input_rows.len().min(vecdb::READ_CHUNK_SIZE);
        inputs.row.prefetch_all_at(&input_rows[..prefetch_end]);

        let places: Vec<_> = tx_rows
            .iter()
            .map(|r| (r.position, *r.total_size as usize))
            .collect();
        let raw_bytes = indexer.read_tx_bytes_batch(&places)?;
        let input_vals = read_sorted(&inputs.row, &input_rows)?;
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
    pub(crate) fn prepare_confirmed_txs(
        &self,
        indices: &[TxIndex],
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

        let tx_heights = self.plugins().mappings.tx_heights.load();
        let mut tx_heights = tx_heights.cursor();
        let heights = sorted
            .iter()
            .map(|&tx| tx_heights.get(tx).data())
            .collect::<Result<Vec<Height>>>()?;

        let (batch, statuses) = self.load_confirmed_txs(&sorted, Some(&heights), true, safe)?;
        let (layouts, prevouts) = {
            let parsed_txs = batch.parse_raw_txs()?;

            // Resolve prevouts into one flat array across the batch (zero per-tx Vec allocs).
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
                    if let Some(script) = revealed.get(input.output_type, vin.script_sig, witness)
                    {
                        prevouts[k] = Some(RawPrevout {
                            script,
                            value: input.value,
                        });
                    } else {
                        unrevealed.push((k, batch.input_rows[k]));
                    }
                }
            }

            // Round 3: resolve unrevealed prevout scripts in sorted (output_type, type_index) order.
            if !unrevealed.is_empty() {
                resolve_unrevealed_prevouts(
                    self.indexer(),
                    &unrevealed,
                    &batch.input_vals,
                    &mut prevouts,
                )?;
            }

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
        if let Some(prepared) = self.prepare_confirmed_txs(indices, guard)? {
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

/// Resolves unrevealed prevout scripts (P2TR, P2A, P2PK, bare multisig, empty, unknown) in
/// sorted `(output_type, type_index)` order for sequential address-store reads.
fn resolve_unrevealed_prevouts(
    indexer: &Indexer<vecdb::Ro>,
    unrevealed: &[(usize, usize)],
    input_vals: &[InputRow],
    prevouts: &mut [Option<RawPrevout>],
) -> Result<()> {
    let inputs = &indexer.vecs().inputs;
    let rows: Vec<usize> = unrevealed.iter().map(|&(_, row)| row).collect();
    let needs_parent = unrevealed
        .iter()
        .any(|&(slot, _)| script_in_parent(input_vals[slot].output_type));
    if needs_parent {
        inputs.txout_index.prefetch_all_at(&rows);
    }
    inputs.type_index.prefetch_all_at(&rows);
    let type_indexes = read_sorted(&*inputs.type_index, &rows)?;
    let parent_txouts = if needs_parent {
        read_sorted(&*inputs.txout_index, &rows)?
    } else {
        Vec::new()
    };
    let mut block_hint = BlockHint::default();
    let mut reads: Vec<(usize, Option<(TxIndex, Vout)>, OutputType, TypeIndex, Sats)> = unrevealed
        .iter()
        .copied()
        .enumerate()
        .map(|(i, (slot, _))| -> Result<_> {
            let input = input_vals[slot];
            let ot = input.output_type;
            let parent = if script_in_parent(ot) {
                let outpoint = inputs
                    .outpoint
                    .resolve_txout_with_hint(parent_txouts[i], &mut block_hint)
                    .data()?;
                Some((outpoint.tx_index(), outpoint.vout()))
            } else {
                None
            };
            Ok((slot, parent, ot, type_indexes[i], input.value))
        })
        .collect::<Result<Vec<_>>>()?;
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
