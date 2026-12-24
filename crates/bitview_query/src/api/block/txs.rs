use crate::{ReadPin, block_span};
use bitcoin::Script;
use bitview_plugin_indexer::{
    Indexer, InputRow, RevealedScripts, SafeLengths, script_in_parent, spend_reveals_script,
};
use bitview_primitives::TypeIndex;
use bitview_api::BlockTxIndex;
use bitview_reader::RawBytesBatch;
use bitview_primitives::{AddressBytes, BlkPosition, Height, OutputType, PrevoutScript, RawPrevout, RawTx, RawTxLayout, Sats, SigOps, SigOps32, TxIndex, TxStatus, Txid, VSize, Vout, Weight, tx_json_capacity, write_confirmed_tx_json};
use vecdb::{ReadableVec, VecIndex};

use super::{AdjacentRows, check_height};
use crate::{Error, OptionData, Query, ResolvedConfirmedTx, Result, read_sorted};

/// Scalar facts for a confirmed transaction used when enriching unseen RBF roots.
pub(crate) struct TransactionRbfFacts {
    pub fee: Sats,
    pub vsize: VSize,
    pub value: Sats,
    pub rbf: bool,
}

/// Raw transaction size above which reading the stored `transactions.txid` beats hashing the
/// base serialization via double-SHA256 (`0` extra I/O on ordinary `< 64 KiB` txs).
const STORED_TXID_MIN_BYTES: usize = 64 * 1024;

/// What the columns say of some confirmed transactions, in ascending order: where their bytes
/// lie, and the rows of their inputs, one after the other.
struct ConfirmedTxRows {
    sigops: Vec<SigOps32>,
    places: Vec<(BlkPosition, usize)>,
    input_offsets: Vec<(usize, usize)>,
    input_rows: Vec<usize>,
}

impl ConfirmedTxRows {
    fn parse<'a>(&self, raw_bytes: &'a RawBytesBatch) -> Result<Vec<RawTx<'a>>> {
        let raw_txs = raw_bytes.iter();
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
    /// In `sorted` order, as all below.
    statuses: Vec<TxStatus>,
    rows: ConfirmedTxRows,
    raw_bytes: RawBytesBatch,
    /// Those known without hashing.
    txids: Vec<Option<Txid>>,
    layouts: Vec<RawTxLayout>,
    prevouts: Vec<Option<RawPrevout>>,
}

/// A loaded transaction's ID and block, and what it moved.
pub(crate) struct ConfirmedPayment<'a> {
    pub(crate) index: TxIndex,
    pub(crate) txid: Txid,
    pub(crate) status: &'a TxStatus,
    /// Each script it spends, then each it pays, with the satoshis: the spent ones negative.
    pub(crate) moves: Vec<(&'a Script, i64)>,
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
        let raw = self.raw_bytes.total_bytes();
        let prevouts = self.prevouts.len() * size_of::<Option<RawPrevout>>();
        raw + prevouts
    }

    pub(crate) fn len(&self) -> usize {
        self.pos_to_sorted.len()
    }

    /// What the transaction at `pos` in the caller's order moved.
    pub(crate) fn payment(&self, pos: usize) -> ConfirmedPayment<'_> {
        let k = self.pos_to_sorted[pos];
        let raw_tx = RawTx::from_layout(&self.raw_bytes[k], self.layouts[k]);
        let (at, count) = self.rows.input_offsets[k];
        let spent = self.prevouts[at..at + count].iter().flatten();
        let spent = spent.map(|prevout| (prevout.script.as_script(), -(u64::from(prevout.value) as i64)));
        let paid = raw_tx.vouts().map(|vout| (Script::from_bytes(vout.script_pubkey), vout.value as i64));
        ConfirmedPayment {
            index: self.sorted[k],
            txid: self.txids[k].unwrap_or_else(|| raw_tx.txid()),
            status: &self.statuses[k],
            moves: spent.chain(paid).collect(),
        }
    }

    /// The JSON of the transaction at `pos` in the caller's order.
    pub(crate) fn write_tx(&self, pos: usize, out: &mut Vec<u8>) {
        let k = self.pos_to_sorted[pos];
        let raw_tx = RawTx::from_layout(&self.raw_bytes[k], self.layouts[k]);
        let txid = self.txids[k].unwrap_or_else(|| raw_tx.txid());
        debug_assert_eq!(txid, raw_tx.txid(), "known txid matches raw transaction");
        let (at, count) = self.rows.input_offsets[k];
        write_confirmed_tx_json(
            &raw_tx,
            self.sorted[k],
            &txid,
            self.rows.sigops[k],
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
        self.write_transactions_json(&indices, guard, &mut out)?;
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
        if tx_index >= guard.lengths().tx_index {
            return Err(Error::UnknownTxid);
        }
        let rows = self.confirmed_tx_rows(&[tx_index], guard)?;
        let raw_bytes = self.indexer().read_tx_bytes_batch(&rows.places)?;
        let input_vals = read_sorted(&self.indexer().vecs().inputs.row, &rows.input_rows)?;
        let raw_tx = rows.parse(&raw_bytes)?[0];
        let value = Sats::from(raw_tx.total_output_value());
        let fee = if raw_tx.is_coinbase() {
            Sats::ZERO
        } else {
            let total_in: u64 = input_vals.iter().map(|r| *r.value).sum();
            Sats::from(
                total_in
                    .checked_sub(raw_tx.total_output_value())
                    .ok_or(Error::Internal("Transaction output exceeds input value"))?,
            )
        };
        let vsize = SigOps::from(rows.sigops[0])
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
    /// its inputs, prevouts and status read under its pin.
    pub(crate) fn confirmed_tx_json(
        &self,
        tx: ResolvedConfirmedTx,
        bytes: Vec<u8>,
    ) -> Result<Vec<u8>> {
        let pin = self.read_pin(tx.pin);
        let prepared = self
            .prepare_confirmed_txs(&[tx.index], None, Some((tx.txid, bytes)), &pin)?
            .data()?;
        drop(pin);
        let mut out = Vec::new();
        prepared.write_tx(0, &mut out);
        Ok(out)
    }

    /// How many bytes the transactions `pin` holds at `indices` take in their blocks.
    pub(crate) fn confirmed_txs_bytes(&self, indices: &[TxIndex], pin: &ReadPin) -> Result<usize> {
        let mut sorted = indices.to_vec();
        sorted.sort_unstable();
        let rows = self.confirmed_tx_rows(&sorted, pin)?;
        Ok(rows.places.iter().map(|&(_, bytes)| bytes).sum())
    }

    /// Reads the `TxRow`s of strictly ascending `sorted` indices that `pin` holds, and asks for
    /// their `InputRow`s, which the caller reads.
    fn confirmed_tx_rows(&self, sorted: &[TxIndex], pin: &ReadPin) -> Result<ConfirmedTxRows> {
        let safe = pin.lengths();
        let vecs = self.indexer().vecs();
        let rows: Vec<usize> = sorted.iter().map(|tx| tx.to_usize()).collect();
        let first_input_rows = AdjacentRows::new(&rows, safe.tx_index.to_usize());
        let column = &vecs.transactions.row;
        column.prefetch_all_at(first_input_rows.as_slice());
        let fetched_tx_rows = read_sorted(column, first_input_rows.as_slice())?;

        let first_input_vals: Vec<_> = fetched_tx_rows.iter().map(|r| r.first_txin_index).collect();
        let mut fetched = first_input_rows.as_slice().iter().zip(&fetched_tx_rows);
        let (places, sigops) = rows
            .iter()
            .map(|&r| {
                let (_, row) = fetched
                    .find(|&(&q, _)| q == r)
                    .expect("requested row fetched");
                ((row.position, *row.total_size as usize), row.total_sigop_cost)
            })
            .unzip();

        let mut input_offsets = Vec::with_capacity(sorted.len());
        let mut input_rows = Vec::new();
        for (first, next) in first_input_rows.spans(&rows, &first_input_vals, safe.txin_index) {
            input_offsets.push((input_rows.len(), next.to_usize() - first.to_usize()));
            input_rows.extend(first.to_usize()..next.to_usize());
        }
        vecs.inputs.row.prefetch_all_at(&input_rows);
        Ok(ConfirmedTxRows { sigops, places, input_offsets, input_rows })
    }

    /// Asks for the `inputs` rows of the prevouts whose script their spend doesn't reveal, which
    /// [`resolve_unrevealed_prevouts`] reads.
    fn prefetch_unrevealed(&self, input_rows: &[usize], input_vals: &[InputRow]) {
        let mut unrevealed_rows = Vec::new();
        let mut parent_rows = Vec::new();
        for (&row, input) in input_rows.iter().zip(input_vals) {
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
        let inputs = &self.indexer().vecs().inputs;
        if !unrevealed_rows.is_empty() {
            inputs.type_index.prefetch_all_at(&unrevealed_rows);
        }
        if !parent_rows.is_empty() {
            inputs.txout_index.prefetch_all_at(&parent_rows);
        }
    }

    /// The one way a page's confirmed transactions are loaded, in `indices` order under `guard`:
    /// an address's, a block's, a kind's, or one whose txid and verified `.blk` bytes are
    /// `verified`. What it returns holds no storage pin, so JSON formatting or streaming cannot
    /// pin rollbacks.
    pub(crate) fn prepare_confirmed_txs(
        &self,
        indices: &[TxIndex],
        queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
        verified: Option<(Txid, Vec<u8>)>,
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

        // What is asked for early arrives while something else is read: the blocks' hashes and times
        // during the rows, the inputs and the large txids during the first transaction's `.blk`
        // bytes, the unrevealed prevouts during the other bytes. If the first bytes had to wait,
        // those others are asked for there, and arrive during the inputs. Bytes that lie together, as
        // a block's do, are all read as the first: the unrevealed prevouts are then waited for alone,
        // since only the inputs say which they are.
        let heights = self.confirmed_heights(&sorted)?;
        self.prefetch_confirmed_statuses(&heights);
        let rows = self.confirmed_tx_rows(&sorted, guard)?;
        let vecs = self.indexer().vecs();
        let large: Vec<usize> = (0..len)
            .filter(|&k| verified.is_none() && rows.places[k].1 >= STORED_TXID_MIN_BYTES)
            .collect();
        let large_rows: Vec<usize> = large.iter().map(|&k| sorted[k].to_usize()).collect();
        vecs.transactions.txid.prefetch_all_at(&large_rows);
        let mut txids = vec![None; len];
        let bytes_read = match verified {
            Some((txid, bytes)) => {
                txids[0] = Some(txid);
                RawBytesBatch::from(bytes).into()
            }
            None => self.indexer().start_tx_bytes_batch(&rows.places)?,
        };
        let input_vals = read_sorted(&vecs.inputs.row, &rows.input_rows)?;
        let statuses = self.confirmed_statuses_bounded(&heights, safe)?;
        self.prefetch_unrevealed(&rows.input_rows, &input_vals);
        let raw_bytes = bytes_read.finish()?;
        for (k, txid) in large.into_iter().zip(read_sorted(&vecs.transactions.txid, &large_rows)?) {
            txids[k] = Some(txid);
        }
        let (layouts, prevouts) = {
            let parsed_txs = rows.parse(&raw_bytes)?;
            let prevouts =
                resolve_batch_prevouts(self.indexer(), &rows, &input_vals, &parsed_txs, queried_addr)?;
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
            rows,
            raw_bytes,
            txids,
            layouts,
            prevouts,
        }))
    }

    /// Zero-copy wire-to-JSON streaming directly into `out`, comma-separated in the caller's
    /// `indices` order. Skips `bitcoin::Transaction` and `bitview_primitives::Transaction` heap
    /// AST construction.
    pub(crate) fn write_transactions_json(
        &self,
        indices: &[TxIndex],
        guard: &ReadPin,
        out: &mut Vec<u8>,
    ) -> Result<()> {
        if let Some(prepared) = self.prepare_confirmed_txs(indices, None, None, guard)? {
            out.reserve(prepared.estimated_json_bytes());
            for pos in 0..prepared.len() {
                if pos > 0 {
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
        check_height(pin, height)?;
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
    rows: &ConfirmedTxRows,
    input_vals: &[InputRow],
    parsed_txs: &[RawTx<'_>],
    queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
) -> Result<Vec<Option<RawPrevout>>> {
    let mut prevouts: Vec<Option<RawPrevout>> = vec![None; rows.input_rows.len()];
    let mut unrevealed = Vec::new();
    let mut revealed = RevealedScripts::default();
    for (t, raw_tx) in parsed_txs.iter().enumerate() {
        if raw_tx.is_coinbase() {
            continue;
        }
        let at = rows.input_offsets[t].0;
        for (j, (vin, witness)) in raw_tx.vins().zip(raw_tx.witnesses()).enumerate() {
            let k = at + j;
            let input = input_vals[k];
            if let Some(script) = revealed.get(input.output_type, vin.script_sig, witness) {
                prevouts[k] = Some(RawPrevout {
                    script,
                    value: input.value,
                });
            } else {
                unrevealed.push((k, rows.input_rows[k]));
            }
        }
    }

    if !unrevealed.is_empty() {
        resolve_unrevealed_prevouts(
            indexer,
            &unrevealed,
            input_vals,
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
/// their `InputRow`s were read ([`Query::prefetch_unrevealed`]).
fn resolve_unrevealed_prevouts(
    indexer: &Indexer<vecdb::Ro>,
    unrevealed: &[(usize, usize)],
    input_vals: &[InputRow],
    queried_addr: Option<(OutputType, TypeIndex, &AddressBytes)>,
    prevouts: &mut [Option<RawPrevout>],
) -> Result<()> {
    let inputs = &indexer.vecs().inputs;
    let rows: Vec<usize> = unrevealed.iter().map(|&(_, row)| row).collect();
    let type_indexes = read_sorted(&*inputs.type_index, &rows)?;
    // The transactions whose bytes hold the other scripts, all looked up together.
    let parent_rows: Vec<usize> = unrevealed
        .iter()
        .filter(|&&(slot, _)| script_in_parent(input_vals[slot].output_type))
        .map(|&(_, row)| row)
        .collect();
    let mut parents = read_sorted(&inputs.outpoint, &parent_rows)?.into_iter();
    let mut reads: Vec<(usize, Option<(TxIndex, Vout)>, OutputType, TypeIndex, Sats)> =
        Vec::with_capacity(unrevealed.len());
    for (i, &(slot, _)) in unrevealed.iter().enumerate() {
        let input = input_vals[slot];
        let ot = input.output_type;
        let ti = type_indexes[i];
        let parent = if script_in_parent(ot) {
            let outpoint = parents.next().flatten().data()?;
            Some((outpoint.tx_index(), outpoint.vout()))
        } else {
            None
        };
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
