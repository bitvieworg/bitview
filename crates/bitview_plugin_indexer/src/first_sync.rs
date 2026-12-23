//! Pass 1 of the first sync: the whole chain from the node's block files into the columns, a group
//! of blocks at a time. Every step of a group runs on all cores but the numbering, and the
//! columns are written on a thread of their own while the next groups are worked.

use std::{
    array, mem,
    sync::{
        Mutex,
        mpsc::{Receiver, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

use bitview_error::{Error, Result};
use bitview_primitives::{
    Lengths, OutPoint, OutputType, ReadBlock, SigOps32, TxIndex, TxOutIndex, Txid, TxidPrefix,
    TypeIndex,
};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use vecdb::Stamp;

use crate::{
    Vecs,
    constants::overwritten_output,
    processor::{
        rows::{Column, Rows, columns},
        transaction::{ComputedTx, analysis::policy},
        txin::InputSource,
        txout::{ProcessedOutput, ProcessedOutputData, process_output},
    },
    stores::{
        DeferredH2iSpool, UtxoKey,
        coins::{Coin, Coins, SHARDS, Script, Shard, shard_of},
    },
};

/// What ends a group, the first reached: enough blocks for every core, few enough that they
/// still fit in memory beside the coins.
const GROUP_BLOCKS: usize = 64;
const GROUP_TXS: usize = 160_000;
const GROUP_BYTES: usize = 128 << 20;
/// Rows and blocks written at once: hundreds of full compressed pages in each large column.
const BATCH_ROWS: usize = 6_000_000;
const BATCH_BLOCKS: usize = 10_000;
/// Columns encoded at once: each one's encoding already spreads over the cores.
const WRITERS: usize = 4;

/// A block, what its outputs are, and its business with the coin table by shard. Every number in
/// it counts from the block's start until `first` is known.
struct Block {
    read: ReadBlock,
    first: Lengths,
    rows: Lengths,
    outputs: Vec<ProcessedOutput>,
    made: [Vec<(UtxoKey, Coin)>; SHARDS],
    spent: [Vec<UtxoKey>; SHARDS],
}

fn key_of(txid: bitcoin::Txid, vout: u32) -> UtxoKey {
    UtxoKey::new(TxidPrefix::from(&Txid::from(txid)), vout)
}

impl Block {
    fn new(read: ReadBlock) -> Self {
        let mut rows = Lengths::default();
        let mut inputs = 0;
        let mut outputs = Vec::with_capacity(read.txdata.iter().map(|tx| tx.output.len()).sum());
        let mut made = array::from_fn(|_| Vec::new());
        let mut spent = array::from_fn(|_| Vec::new());
        for (index, tx) in read.txdata.iter().enumerate() {
            inputs += tx.input.len();
            for from in tx.input.iter().map(|input| input.previous_output) {
                if !from.is_null() {
                    let key = key_of(from.txid, from.vout);
                    spent[shard_of(key)].push(key);
                }
            }
            let txid = read.compute_txid_and_sizes(index).0;
            for (vout, txout) in tx.output.iter().enumerate() {
                let output = process_output(&txout.script_pubkey, read.height());
                let output_type = output.output_type;
                let type_index = if output_type.is_addr() {
                    TypeIndex::from(0u32)
                } else {
                    let type_index = rows.to_type_index(output_type);
                    count(&mut rows, output_type);
                    type_index
                };
                if !output.is_unspendable {
                    let key = key_of(txid, vout as u32);
                    let coin = Coin {
                        txout_index: TxOutIndex::from(outputs.len()),
                        value: txout.value.into(),
                        output_type,
                        script: Script {
                            type_index,
                            legacy_sigop_cost: output.legacy_sigop_cost,
                            is_post_quantum: output.is_post_quantum,
                        },
                    };
                    made[shard_of(key)].push((key, coin));
                }
                outputs.push(output);
            }
        }
        rows.add_block(read.txdata.len(), inputs, outputs.len());
        Self { read, first: Lengths::default(), rows, outputs, made, spent }
    }

    /// Starts the block at `lengths`, which moves past it.
    fn start_at(&mut self, lengths: &mut Lengths) {
        self.first = *lengths;
        let rows = &self.rows;
        lengths.add_block(rows.tx_index.into(), rows.txin_index.into(), rows.txout_index.into());
        macro_rules! add {
            ($($index:ident)+) => {
                $(lengths.$index = lengths.$index + usize::from(rows.$index);)+
            };
        }
        add!(op_return_output_index p2ms_output_index empty_script_output_index unknown_script_output_index);
    }

    /// `coin` of this block with its numbers in the chain.
    fn numbered(&self, mut coin: Coin) -> Coin {
        coin.txout_index += self.first.txout_index;
        if !coin.output_type.is_addr() {
            let first = self.first.to_type_index(coin.output_type);
            coin.script.type_index = first + coin.script.type_index;
        }
        coin
    }

    /// The block's rows; `coins` are the outputs it spends, by shard, in the order of `spent`.
    fn rows(&self, coins: [&[Option<Coin>]; SHARDS]) -> Result<Rows> {
        let mut coins = coins.map(|coins| coins.iter());
        let read = &self.read;
        let mut txs: Vec<_> = read
            .txdata
            .iter()
            .enumerate()
            .map(|(index, tx)| {
                let (txid, base_size, total_size) = read.compute_txid_and_sizes(index);
                let tx_index = self.first.tx_index + TxIndex::from(index);
                ComputedTx::new(tx_index, tx, Txid::from(txid), base_size, total_size)
            })
            .collect();
        ComputedTx::set_block_offsets(&mut txs);

        let counts_sigops = policy::tracks_executed_legacy_sigops(read.height());
        let mut inputs = Vec::with_capacity(self.rows.txin_index.into());
        for from in read.txdata.iter().flat_map(|tx| &tx.input).map(|input| input.previous_output) {
            if from.is_null() {
                inputs.push(InputSource::Coinbase);
                continue;
            }
            let Some(coin) = coins[shard_of(key_of(from.txid, from.vout))].next().copied().flatten() else {
                return Err(Error::NotFound(format!(
                    "Block {} spends {from}, which is not among the unspent outputs",
                    read.height()
                )));
            };
            inputs.push(InputSource::PreviousBlock {
                // Neither is stored in pass 1, nor read by the analysis.
                outpoint: OutPoint::COINBASE,
                type_index: TypeIndex::COINBASE,
                txout_index: coin.txout_index,
                output_type: coin.output_type,
                legacy_sigop_cost: if counts_sigops { coin.script.legacy_sigop_cost } else { SigOps32::ZERO },
                value: coin.value,
                is_post_quantum: coin.script.is_post_quantum,
            });
        }
        Ok(Rows::new(read, self.first, &txs, &inputs, &self.outputs))
    }
}

fn count(rows: &mut Lengths, output_type: OutputType) {
    match output_type {
        OutputType::OpReturn => _ = rows.op_return_output_index.copy_then_increment(),
        OutputType::P2MS => _ = rows.p2ms_output_index.copy_then_increment(),
        OutputType::EmptyScript => _ = rows.empty_script_output_index.copy_then_increment(),
        OutputType::UnknownScript => _ = rows.unknown_script_output_index.copy_then_increment(),
        _ => unreachable!("an address has no row of its own yet"),
    }
}

/// Where the pass's time goes, on the thread that leads it.
#[derive(Debug, Default)]
pub struct Clocks {
    pub blocks: Duration,
    pub outputs: Duration,
    pub growing: Duration,
    pub coins: Duration,
    pub rows: Duration,
    /// Within `rows`, on its own thread.
    pub addresses: Duration,
    pub freeing: Duration,
    /// For the writer to take a full batch.
    pub writer: Duration,
    /// The writer's own work, beside all of the above.
    pub writing: Duration,
}

fn timed<T>(clock: &mut Duration, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let made = work();
    *clock += start.elapsed();
    made
}

pub struct FirstSync<'a> {
    pub coins: Coins,
    pub lengths: Lengths,
    pub addresses: &'a mut DeferredH2iSpool,
    pub clocks: Clocks,
}

impl FirstSync<'_> {
    /// Indexes `blocks`, the chain's from `lengths` on, into `vecs`.
    pub fn run(
        &mut self,
        mut blocks: impl Iterator<Item = Result<ReadBlock>>,
        vecs: &mut Vecs,
    ) -> Result<()> {
        thread::scope(|s| {
            // Holds nothing: one batch is written while the next fills, and no third waits.
            let (send, batches) = sync_channel(0);
            let writer = s.spawn(move || write_all(vecs, batches));
            let read = self.read(&mut blocks, |batch| send.send(batch).is_ok());
            drop(send);
            // The writer's error comes first: it is why the reading stopped.
            self.clocks.writing = writer.join().unwrap()?;
            read
        })
    }

    fn read(
        &mut self,
        blocks: &mut impl Iterator<Item = Result<ReadBlock>>,
        send: impl Fn((Vec<Rows>, Lengths)) -> bool,
    ) -> Result<()> {
        let mut batch = Vec::new();
        let mut rows = 0;
        loop {
            let group = timed(&mut self.clocks.blocks, || next_group(blocks))?;
            let ended = group.is_empty();
            if !ended {
                let made = self.group(group)?;
                rows += made.iter().map(Rows::len).sum::<usize>();
                batch.extend(made);
            }
            if rows >= BATCH_ROWS || batch.len() >= BATCH_BLOCKS || (ended && !batch.is_empty()) {
                rows = 0;
                let full = (mem::take(&mut batch), self.lengths);
                if !timed(&mut self.clocks.writer, || send(full)) {
                    return Ok(());
                }
            }
            if ended {
                return Ok(());
            }
        }
    }

    fn group(&mut self, group: Vec<ReadBlock>) -> Result<Vec<Rows>> {
        let Self { coins, lengths, addresses, clocks } = self;
        let mut group: Vec<_> =
            timed(&mut clocks.outputs, || group.into_par_iter().with_max_len(1).map(Block::new).collect());
        for block in &mut group {
            block.start_at(lengths);
        }
        let blocks = &group;

        timed(&mut clocks.growing, || {
            coins.make_room(array::from_fn(|s| blocks.iter().map(|block| block.made[s].len()).sum()));
        });
        let spent: Vec<Vec<_>> = timed(&mut clocks.coins, || {
            let shards = coins.0.par_iter_mut().enumerate().with_max_len(1);
            shards.map(|(s, shard)| trade(shard, s, blocks)).collect()
        });

        let mut spooling = Duration::ZERO;
        let (rows, spooled) = timed(&mut clocks.rows, || {
            rayon::join(
                || {
                    let numbered = blocks.par_iter().enumerate().with_max_len(1);
                    numbered
                        .map(|(b, block)| block.rows(array::from_fn(|s| &spent[s][b][..])))
                        .collect::<Result<Vec<_>>>()
                },
                || timed(&mut spooling, || spool(addresses, blocks)),
            )
        });
        clocks.addresses += spooling;
        // The reader's threads allocated them: freed on one thread, they would hold up the next group.
        timed(&mut clocks.freeing, || group.into_par_iter().for_each(drop));
        spooled?;
        rows
    }
}

/// What `blocks` spend of shard `s`, by block, in the order of `spent`. All their outputs come
/// first, then their inputs: an output is spent once, so the order within the group changes
/// nothing. A coin the group both makes and spends never enters the table: half of them today.
fn trade(shard: &mut Shard, s: usize, blocks: &[Block]) -> Vec<Vec<Option<Coin>>> {
    let mut coins: Vec<_> = blocks.iter().map(|block| vec![None; block.spent[s].len()]).collect();
    let mut wanted = FxHashMap::default();
    wanted.reserve(coins.iter().map(Vec::len).sum());
    for (b, block) in blocks.iter().enumerate() {
        wanted.extend(block.spent[s].iter().enumerate().map(|(i, &key)| (key, (b, i))));
    }
    // A repeated coinbase takes the older one's place: its block starts a run.
    for run in blocks.chunk_by(|_, block| overwritten_output(block.first.height).is_none()) {
        if overwritten_output(run[0].first.height).is_some() {
            let again: Vec<_> = run[0].made[s].iter().map(|&(key, _)| key).collect();
            shard.take_all(&again);
        }
        let made = run.iter().flat_map(|block| {
            block.made[s].iter().map(move |&(key, coin)| (key, block.numbered(coin)))
        });
        shard.insert_all(made.filter(|&(key, coin)| {
            let spend = wanted.remove(&key);
            if let Some((b, i)) = spend {
                coins[b][i] = Some(coin);
            }
            spend.is_none()
        }));
    }
    for (block, coins) in blocks.iter().zip(&mut coins) {
        let older = |&(i, _): &(usize, UtxoKey)| coins[i].is_none();
        let (at, keys): (Vec<_>, Vec<_>) =
            block.spent[s].iter().copied().enumerate().filter(older).unzip();
        for (i, coin) in at.into_iter().zip(shard.take_all(&keys)) {
            coins[i] = coin;
        }
    }
    coins
}

/// Whether a group of so many blocks, transactions and bytes takes no other block.
pub fn is_full(blocks: usize, txs: usize, bytes: usize) -> bool {
    blocks >= GROUP_BLOCKS || txs >= GROUP_TXS || bytes >= GROUP_BYTES
}

fn next_group(blocks: &mut impl Iterator<Item = Result<ReadBlock>>) -> Result<Vec<ReadBlock>> {
    let mut group = Vec::with_capacity(GROUP_BLOCKS);
    let (mut txs, mut bytes) = (0, 0);
    while !is_full(group.len(), txs, bytes) {
        let Some(block) = blocks.next().transpose()? else {
            break;
        };
        txs += block.txdata.len();
        bytes += block.bytes_len();
        group.push(block);
    }
    Ok(group)
}

/// Spools the group's addresses, in the order of its outputs.
fn spool(addresses: &mut DeferredH2iSpool, group: &[Block]) -> Result<()> {
    for block in group {
        let txouts = block.read.txdata.iter().flat_map(|tx| &tx.output);
        for (index, (txout, output)) in txouts.zip(&block.outputs).enumerate() {
            if let ProcessedOutputData::Address(hash) = output.data {
                let txout_index = block.first.txout_index + TxOutIndex::from(index);
                addresses.record(output.output_type, hash, txout_index, &txout.script_pubkey)?;
            }
        }
    }
    Ok(())
}

fn write_all(vecs: &mut Vecs, batches: Receiver<(Vec<Rows>, Lengths)>) -> Result<Duration> {
    let mut writing = Duration::ZERO;
    for (rows, lengths) in batches {
        timed(&mut writing, || write(vecs, &rows, &lengths))?;
    }
    Ok(writing)
}

/// Appends `rows` to the columns, which then hold `lengths`.
fn write(vecs: &mut Vecs, rows: &[Rows], lengths: &Lengths) -> Result<()> {
    for block in rows {
        block.push_block(vecs);
    }
    fill(columns(vecs, rows), Stamp::from(lengths.last_height().unwrap_or_default()))?;
    vecs.write_for(lengths, true)
}

fn fill(columns: Vec<Column<'_>>, stamp: Stamp) -> Result<()> {
    let columns = Mutex::new(columns.into_iter());
    let next = || columns.lock().unwrap().next();
    thread::scope(|s| {
        let writers = [(); WRITERS].map(|()| {
            s.spawn(|| -> Result<()> {
                while let Some(column) = next() {
                    column().stamped_write(stamp)?;
                }
                Ok(())
            })
        });
        writers.into_iter().try_for_each(|writer| writer.join().unwrap())
    })
}
