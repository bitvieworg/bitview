//! One block's rows in every column its transactions, inputs and outputs fill, made off the
//! columns: any thread can make them, and they are appended in chain order later.

use bitcoin::{VarInt, Weight, block::Header};
use bitview_primitives::{
    BlkPosition, BlockHash, Boolean, CoinbaseTag, Lengths, OutputType, RawLockTime, RawSequence,
    ReadBlock, Sats, SigOps32, Timestamp, TxInIndex, TxIndex, TxOutIndex, TxVersion, Txid, Weight32,
};
use vecdb::{AnyStoredVec, VecIndex, VecValue, WritableVec};

use super::{
    transaction::{
        ComputedTx,
        analysis::{analyze_transaction, policy},
    },
    txin::InputSource,
    txout::{ProcessedOutput, ProcessedOutputData, op_return},
};
use crate::{
    BlockCounters, InputRow, TransactionCounts, TxFeatureFlags, TxRow, Vecs, lengths::IndexerLengths,
    vecs::TransactionFeaturesVecs,
};

pub struct Rows {
    /// Where the block's rows start.
    pub first: Lengths,
    hash: BlockHash,
    header: Header,
    position: BlkPosition,
    coinbase_tag: CoinbaseTag,
    coinbase_sequence: RawSequence,
    coinbase_locktime: RawLockTime,
    size: usize,
    weight: Weight,
    segwit_count: u16,
    segwit_size: usize,
    segwit_weight: Weight,
    counters: BlockCounters,
    counts: TransactionCounts,

    txid: Vec<Txid>,
    tx_version: Vec<TxVersion>,
    raw_locktime: Vec<RawLockTime>,
    tx_weight: Vec<Weight32>,
    tx_row: Vec<TxRow>,
    first_txout_index: Vec<TxOutIndex>,
    features: Vec<TxFeatureFlags>,

    input_tx_index: Vec<TxIndex>,
    input_txout_index: Vec<TxOutIndex>,
    input_row: Vec<InputRow>,

    value: Vec<Sats>,
    output_type: Vec<OutputType>,
    is_unspendable: Vec<Boolean>,

    op_return: Vec<(TxIndex, op_return::Facts)>,
    p2ms: Vec<(TxIndex, SigOps32)>,
    empty_script: Vec<TxIndex>,
    unknown_script: Vec<(TxIndex, SigOps32, bool)>,
}

impl Rows {
    /// The rows of `block`, which starts at `first`: `inputs` and `outputs` are what each of its
    /// inputs spends and each of its outputs is, in order.
    pub fn new(
        block: &ReadBlock,
        first: Lengths,
        txs: &[ComputedTx<'_>],
        inputs: &[InputSource],
        outputs: &[ProcessedOutput],
    ) -> Self {
        let coinbase = &block.txdata[0];
        let overhead = Header::SIZE + VarInt::from(txs.len()).size();
        let mut rows = Self {
            first,
            hash: *block.hash(),
            header: block.header,
            position: block.position(),
            coinbase_tag: block.coinbase_tag(),
            coinbase_sequence: coinbase.input[0].sequence.0.into(),
            coinbase_locktime: coinbase.lock_time.into(),
            size: overhead,
            weight: Weight::from_non_witness_data_size(overhead as u64),
            segwit_count: 0,
            segwit_size: 0,
            segwit_weight: Weight::ZERO,
            counters: BlockCounters::default(),
            counts: TransactionCounts::default(),
            txid: Vec::with_capacity(txs.len()),
            tx_version: Vec::with_capacity(txs.len()),
            raw_locktime: Vec::with_capacity(txs.len()),
            tx_weight: Vec::with_capacity(txs.len()),
            tx_row: Vec::with_capacity(txs.len()),
            first_txout_index: Vec::with_capacity(txs.len()),
            features: Vec::with_capacity(txs.len()),
            input_tx_index: Vec::with_capacity(inputs.len()),
            input_txout_index: Vec::with_capacity(inputs.len()),
            input_row: Vec::with_capacity(inputs.len()),
            value: Vec::with_capacity(outputs.len()),
            output_type: Vec::with_capacity(outputs.len()),
            is_unspendable: Vec::with_capacity(outputs.len()),
            op_return: Vec::new(),
            p2ms: Vec::new(),
            empty_script: Vec::new(),
            unknown_script: Vec::new(),
        };
        let sigops = policy::tracks_executed_legacy_sigops(block.height());
        for (tx, position) in txs.iter().zip(block.tx_positions()) {
            rows.add_transaction(tx, position, sigops, inputs, outputs);
            rows.add_inputs(tx, inputs, outputs);
            rows.add_outputs(tx, outputs);
        }
        rows
    }

    fn add_transaction(
        &mut self,
        tx: &ComputedTx<'_>,
        position: BlkPosition,
        tracks_executed_legacy_sigops: bool,
        inputs: &[InputSource],
        outputs: &[ProcessedOutput],
    ) {
        let analysis = analyze_transaction(
            tx,
            self.first.height,
            self.first.tx_index,
            tracks_executed_legacy_sigops,
            inputs,
            outputs,
            &mut self.counters,
        );
        let version = TxVersion::from(tx.tx.version);
        let weight = tx.weight();
        self.size += tx.total_size as usize;
        self.weight += weight;
        if tx.is_segwit() && !tx.is_coinbase(self.first.tx_index) {
            self.segwit_count += 1;
            self.segwit_size += tx.total_size as usize;
            self.segwit_weight += weight;
        }
        self.counts.add_base(tx.tx.input.len(), tx.tx.output.len(), version);
        TransactionFeaturesVecs::count(analysis.features, &mut self.counts);

        self.txid.push(tx.txid);
        self.tx_version.push(version);
        self.raw_locktime.push(tx.tx.lock_time.into());
        self.tx_weight.push(weight.into());
        self.tx_row.push(TxRow::new(
            position,
            self.first.txin_index + TxInIndex::from(tx.input_offset),
            tx.total_size.into(),
            analysis.total_sigop_cost,
        ));
        self.first_txout_index
            .push(self.first.txout_index + TxOutIndex::from(tx.output_offset));
        self.features.push(analysis.features);
    }

    fn add_inputs(&mut self, tx: &ComputedTx<'_>, inputs: &[InputSource], outputs: &[ProcessedOutput]) {
        for input in tx.inputs(inputs) {
            let (txout_index, value, output_type) = match *input {
                InputSource::Coinbase => (TxOutIndex::COINBASE, Sats::MAX, OutputType::UnknownScript),
                InputSource::PreviousBlock { txout_index, value, output_type, .. } => {
                    (txout_index, value, output_type)
                }
                InputSource::SameBlock { txout_index, value, txout_offset, .. } => {
                    (txout_index, value, outputs[txout_offset].output_type)
                }
            };
            self.input_tx_index.push(tx.tx_index);
            self.input_txout_index.push(txout_index);
            self.input_row.push(InputRow::new(value, output_type));
        }
    }

    fn add_outputs(&mut self, tx: &ComputedTx<'_>, outputs: &[ProcessedOutput]) {
        for (txout, output) in tx.tx.output.iter().zip(tx.outputs(outputs)) {
            self.value.push(txout.value.into());
            self.output_type.push(output.output_type);
            self.is_unspendable.push(output.is_unspendable.into());
            let cost = output.legacy_sigop_cost;
            match (output.data, output.output_type) {
                (ProcessedOutputData::OpReturn(facts), _) => self.op_return.push((tx.tx_index, facts)),
                (_, OutputType::P2MS) => self.p2ms.push((tx.tx_index, cost)),
                (_, OutputType::EmptyScript) => self.empty_script.push(tx.tx_index),
                (_, OutputType::UnknownScript) => {
                    self.unknown_script.push((tx.tx_index, cost, output.is_post_quantum));
                }
                _ => {}
            }
        }
    }

    /// The rows of the transactions, inputs and outputs: what a write batch is counted in.
    pub fn len(&self) -> usize {
        self.txid.len() + self.input_row.len() + self.value.len()
    }

    /// Appends the block's own row to the columns that hold one a block.
    pub fn push_block(&self, vecs: &mut Vecs) {
        let height = self.first.height;
        self.first.push(vecs, true);
        let blocks = &mut vecs.blocks;
        blocks.blockhash.debug_checked_push(height, self.hash);
        blocks.coinbase_tag.debug_checked_push(height, self.coinbase_tag.clone());
        blocks.difficulty.debug_checked_push(height, self.header.difficulty_float().into());
        blocks.timestamp.debug_checked_push(height, Timestamp::from(self.header.time));
        blocks.version.debug_checked_push(height, (self.header.version.to_consensus() as u32).into());
        blocks.position.debug_checked_push(height, self.position);
        blocks.coinbase_sequence.debug_checked_push(height, self.coinbase_sequence);
        blocks.coinbase_locktime.debug_checked_push(height, self.coinbase_locktime);
        blocks.size.debug_checked_push(height, self.size.into());
        blocks.weight.debug_checked_push(height, self.weight.into());
        blocks.segwit_tx_count.debug_checked_push(height, self.segwit_count.into());
        blocks.segwit_tx_size.debug_checked_push(height, self.segwit_size.into());
        blocks.segwit_tx_weight.debug_checked_push(height, self.segwit_weight.into());
        vecs.transactions.features.push_counts(height, &self.counts);
        vecs.transactions.versions.push(height, &self.counts);
        vecs.transactions.counters.push(height, &self.counters);
    }
}

/// A column that is still to receive its rows: called, it appends them and gives itself back.
pub type Column<'a> = Box<dyn (FnOnce() -> &'a mut (dyn AnyStoredVec + 'a)) + Send + 'a>;

/// The columns that hold a row for each transaction, input or output of `blocks`, the longest to
/// write first. None needs another, so they can be filled side by side.
pub fn columns<'a>(vecs: &'a mut Vecs, blocks: &'a [Rows]) -> Vec<Column<'a>> {
    let Vecs { transactions, inputs, outputs, scripts, op_return, .. } = vecs;
    macro_rules! column {
        ($vec:expr, $rows:ident, |$row:pat_param| $value:expr) => {
            column($vec, blocks, |block| &block.$rows, |$row| $value)
        };
    }
    let mut columns = vec![
        column!(&mut *inputs.txout_index, input_txout_index, |&row| row),
        column!(&mut transactions.txid, txid, |&row| row),
        column!(&mut inputs.row, input_row, |&row| row),
        column!(&mut transactions.row, tx_row, |&row| row),
        column!(&mut outputs.value, value, |&row| row),
        column!(&mut inputs.tx_index, input_tx_index, |&row| row),
        column!(&mut *transactions.weight, tx_weight, |&row| row),
        column!(&mut transactions.first_txout_index, first_txout_index, |&row| row),
        column!(&mut transactions.raw_locktime, raw_locktime, |&row| row),
        column!(&mut outputs.output_type, output_type, |&row| row),
        column!(&mut outputs.is_unspendable, is_unspendable, |&row| row),
        column!(&mut op_return.to_tx_index, op_return, |&(tx, _)| tx),
        column!(&mut *op_return.post_op_return_bytes, op_return, |(_, facts)| facts.post_op_return_bytes),
        column!(&mut op_return.kind, op_return, |(_, facts)| facts.kind),
        column!(&mut transactions.tx_version, tx_version, |&row| row),
        column!(&mut scripts.p2ms.to_tx_index, p2ms, |&(tx, _)| tx),
        column!(&mut *scripts.p2ms.legacy_sigop_cost, p2ms, |&(_, cost)| cost),
        column!(&mut scripts.empty_script.to_tx_index, empty_script, |&tx| tx),
        column!(&mut scripts.unknown_script.to_tx_index, unknown_script, |&(tx, ..)| tx),
        column!(&mut *scripts.unknown_script.legacy_sigop_cost, unknown_script, |&(_, cost, _)| cost),
        column!(&mut scripts.is_post_quantum, unknown_script, |&(.., marked)| marked.into()),
    ];
    columns.extend(transactions.features.flags_mut().map(|(vec, flag)| {
        column(vec, blocks, |block| &block.features, move |row| row.is_set(flag).into())
    }));
    columns
}

fn column<'a, I: VecIndex, T: VecValue, R: 'a>(
    vec: &'a mut (impl WritableVec<I, T> + Send),
    blocks: &'a [Rows],
    rows: impl Fn(&'a Rows) -> &'a Vec<R> + Send + 'a,
    value: impl Fn(&'a R) -> T + Send + 'a,
) -> Column<'a> {
    Box::new(move || {
        let len = blocks.iter().map(|block| rows(block).len()).sum();
        vec.push_all(len, blocks.iter().flat_map(rows).map(value));
        vec
    })
}
