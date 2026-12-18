use std::{
    mem,
    ops::{ControlFlow, Range},
};

use bitview_cohort::{AddressType, AddressTypeId, AmountRange};
use bitview_distribution::readers::{BatchColumns, BlockBounds, ColumnReaders, index_range};
use bitview_plugin_indexer::{Indexer, genesis_output, overwritten_output};
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{AddrTypeId, ByAddrType, Count, TypeIndex};
use bitview_vecs::PerBlockCumulativeRolling;
use brk_error::{OptionData, Result};
use brk_exit::Exit;
use brk_types::{Cents, Height, OutputType, Sats, TxIndex};
use rayon::prelude::*;
use tracing::info;
use vecdb::{AnyVec, ReadableVec, Stamp, VecIndex, unlikely};

use super::{AddrReaders, Workspace};
use crate::{
    Vecs,
    addr::{AddrMetricsState, AddressVecs, Calendar, Changed, MemberState, SHARDS, shard_of},
    balance::Balances,
    block::{
        AddrBlockEntry, AddrCache, AddrTypeLookup, Outflow, ShardBlocks, TxCounts, TypeBlock,
        apply_lost, apply_receive, apply_send, for_each_addr_in_block,
    },
    compute::write::{UnpublishedState, write},
    exposure::Exposure,
    state::{AddrCohortState, AddrStates, BalanceTables, CohortLog},
};

/// A batch's per-block series values and band updates, deferred to run beside the next batch's
/// loading and grouping, which read neither the bands nor the series.
struct PendingApply {
    first_height: usize,
    /// The counters the batch's shards started from.
    base: AddrMetricsState,
    ids: Vec<Option<AddressTypeId>>,
    processed: Vec<(CohortLog, Option<MemberState>)>,
    /// Each block's outputs paying an address the same transaction spends from.
    direct_reuse: Vec<Count>,
    outflows: Vec<Outflow>,
}

impl PendingApply {
    /// Each block in order: its cohort changes into the bands, then every series' value.
    #[allow(
        clippy::too_many_arguments,
        reason = "disjoint borrows of `Vecs`: the next batch's shards read `vecs.state` beside it"
    )]
    fn apply(
        self,
        all: &mut AddressVecs,
        types: &mut AddressType<AddressVecs>,
        exposure: &mut Exposure,
        balances: &mut Balances,
        reuse_total: &mut PerBlockCumulativeRolling<Count>,
        amount_range: &mut AmountRange<AddrCohortState>,
        tables: &mut BalanceTables,
        prices: &[Cents],
    ) {
        let Self {
            first_height,
            base,
            ids,
            processed,
            direct_reuse,
            outflows,
        } = self;
        let block_count = direct_reuse.len();
        let mut metrics = base.clone();
        let mut exposed_supply = base.all().exposed.supply;
        for (offset, (direct_reuse, outflow)) in direct_reuse.into_iter().zip(outflows).enumerate()
        {
            let height = first_height + offset;
            if unlikely(height.is_multiple_of(100)) {
                info!("Computing address metrics at block {height}...");
            }
            metrics.clone_from(&base);
            for (id, blocks) in ids.iter().zip(processed.chunks(block_count)) {
                if let (Some(id), (cohorts, Some(member))) = (*id, &blocks[offset]) {
                    cohorts.apply_to(amount_range, tables, id);
                    metrics.add_member_delta(id, *member, &base);
                }
            }
            let root = metrics.all();
            all.push(&root);
            for (member, member_state) in types.iter_mut().zip(metrics.types.iter()) {
                member.push(member_state);
            }
            debug_assert_eq!(
                tables.exposed.totals().1,
                u64::from(root.exposed.supply),
                "the exposed balances hold the exposed supply at {height}"
            );
            debug_assert_eq!(
                tables.breakdown.totals(),
                (root.funded, u64::from(root.supply)),
                "the breakdown holds every funded address and the address supply at {height}"
            );
            let ranking = tables.exposed.ranking(root.exposed.supply);
            exposure.push(&root, exposed_supply, outflow, ranking, prices[height]);
            exposed_supply = root.exposed.supply;
            balances.push(amount_range, prices[height]);
            reuse_total.push_block(direct_reuse);
            amount_range
                .iter_mut()
                .for_each(|state| state.inner.reset_block());
        }
    }
}

/// A BIP30-overwritten coinbase output, removed from its P2PK65 address without a spend.
#[derive(Clone, Copy)]
pub(crate) struct Lost {
    pub height: usize,
    pub type_index: TypeIndex,
    pub value: Sats,
    pub creation_price: Cents,
}

/// Collects every BIP30-overwritten coinbase output within `blocks`.
pub(crate) fn collect_lost(
    indexer: &Indexer,
    prices: &[Cents],
    blocks: Range<usize>,
) -> Result<Vec<Lost>> {
    blocks
        .filter_map(|height| {
            let (origin, supply) = overwritten_output(Height::from(height))?;
            Some((height, origin, supply.value))
        })
        .map(|(height, origin, value)| -> Result<Lost> {
            let vecs = indexer.vecs();
            let coinbase = vecs
                .transactions
                .first_tx_index
                .collect_one(origin)
                .data()?;
            let output = vecs
                .transactions
                .first_txout_index
                .collect_one(coinbase)
                .data()?;
            debug_assert_eq!(
                vecs.outputs.output_type.collect_one(output),
                Some(OutputType::P2PK65)
            );
            Ok(Lost {
                height,
                type_index: vecs.outputs.type_index.collect_one(output).data()?,
                value,
                creation_price: prices[usize::from(origin)],
            })
        })
        .collect()
}

/// Collects per-block calendar year indices and the year start heights for `blocks`.
pub(crate) fn collect_years(
    mappings: &MappingsVecs,
    blocks: Range<usize>,
) -> (Vec<usize>, Vec<Height>) {
    let years = mappings
        .height
        .year1
        .collect_range_at(blocks.start, blocks.end)
        .into_iter()
        .map(VecIndex::to_usize)
        .collect();
    let year_starts = mappings.first_height.year1.collect();
    (years, year_starts)
}

/// Flush the address cache early once it holds this many addresses (checked after each batch):
/// it bounds the cache's tables (about 57 bytes a slot) however busy the chain gets. Run alone to
/// ~970,750 blocks (16 GB Mac mini, external SSD), the plugin takes 556 s and peaks at 8.4 GiB;
/// 32M takes 552 s and 9.8 GiB, 16M 632 s and 7.2 GiB.
const MAX_CACHED_ADDRS: usize = 24_000_000;

/// Read-only chain context shared by every batch of a replay.
#[derive(Clone, Copy)]
pub struct ReplayEnv<'a> {
    pub indexer: &'a Indexer,
    pub mappings: &'a MappingsVecs,
    pub prices: &'a [Cents],
    pub exit: &'a Exit,
}

/// Batch-pipelined incremental block replay driver used by [`process_chunk`]. Returns the next
/// height after the last completed batch.
fn run_blocks(
    vecs: &mut Vecs,
    addr_states: &mut AddrStates,
    env: ReplayEnv<'_>,
    columns: &mut ColumnReaders<'_>,
    cache: &mut AddrCache,
    readers: &AddrReaders,
    blocks: Range<usize>,
) -> Result<usize> {
    let ReplayEnv {
        indexer,
        mappings,
        prices,
        exit: _,
    } = env;
    let start_usize = blocks.start;
    let end_usize = blocks.end;

    let height_to_first_tx_index = &indexer.vecs().transactions.first_tx_index;
    let mut tx_in_counts_cursor = mappings.tx_index.input_count.cursor();
    let mut tx_out_counts_cursor = mappings.tx_index.output_count.cursor();
    let mut batch_tx_in_counts: Vec<Count> = Vec::new();
    let mut batch_tx_out_counts: Vec<Count> = Vec::new();

    let height_to_first_tx_index_vec: Vec<TxIndex> = height_to_first_tx_index.collect_range_at(
        start_usize,
        (end_usize + 1).min(height_to_first_tx_index.len()),
    );

    let lost = collect_lost(indexer, prices, blocks.clone())?;
    let (years, year_starts) = collect_years(mappings, blocks.clone());
    let tx_count = indexer.vecs().transactions.txid.len();

    // Each type's first address index per block of the range, for telling new addresses apart.
    let addrs = &indexer.vecs().addrs;
    macro_rules! first_indexes {
        ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
            ByAddrType {
                $($field: addrs
                    .$field
                    .first_index
                    .collect_range_at(start_usize, end_usize)
                    .into_iter()
                    .map(|index| TypeIndex::from(index.to_usize()))
                    .collect::<Vec<_>>(),)+
            }
        };
    }
    let first_indexes = bitview_primitives::with_address_storage_types!(first_indexes);

    let bounds = BlockBounds::new(indexer, blocks);
    let mut next = end_usize;
    let mut pending: Option<PendingApply> = None;
    columns.for_each_batch(&bounds, |batch, columns| {
        let offset = batch.blocks.start - start_usize;
        let end_offset = batch.blocks.end - start_usize;
        let BatchColumns {
            output_values,
            output_types,
            output_indexes,
            input_values,
            input_heights,
            input_types,
            input_indexes,
        } = columns;

        let first_addr_indexes = ByAddrType::from_fn(|id| id.select(&first_indexes)[offset]);

        let previous = pending.take();
        let (all, types, exposure, balances, reuse_total) = (
            &mut vecs.all,
            &mut vecs.types,
            &mut vecs.exposure,
            &mut vecs.balances,
            &mut vecs.direct_reuse,
        );
        let amount_range = &mut addr_states.amount_range;
        let tables = &mut addr_states.tables;
        let state = &vecs.state;
        let batch_tx_range =
            index_range(&height_to_first_tx_index_vec, offset, end_offset, tx_count);
        let (_, (mut lanes, direct_reuse)) = rayon::join(
            || {
                if let Some(previous) = previous {
                    previous.apply(
                        all,
                        types,
                        exposure,
                        balances,
                        reuse_total,
                        amount_range,
                        tables,
                        prices,
                    );
                }
            },
            || {
                rayon::join(
                    || {
                        cache.load_addresses(
                            output_types
                                .iter()
                                .copied()
                                .zip(output_indexes.iter().copied())
                                .chain(
                                    input_types
                                        .iter()
                                        .copied()
                                        .zip(input_indexes.iter().copied()),
                                ),
                            &first_addr_indexes,
                            readers,
                            state,
                        );
                    },
                    || {
                        rayon::join(
                            || {
                                tx_in_counts_cursor.collect_range_into_at(
                                    batch_tx_range.start,
                                    batch_tx_range.end,
                                    &mut batch_tx_in_counts,
                                );
                            },
                            || {
                                tx_out_counts_cursor.collect_range_into_at(
                                    batch_tx_range.start,
                                    batch_tx_range.end,
                                    &mut batch_tx_out_counts,
                                );
                            },
                        );
                    },
                );

                let batch_in_counts = batch_tx_in_counts.as_slice();
                let batch_out_counts = batch_tx_out_counts.as_slice();

                // Group each block's outputs and inputs by address, blocks in parallel.
                let groups = batch
                    .blocks
                    .clone()
                    .into_par_iter()
                    .map(|height| {
                        let offset = height - start_usize;
                        let transactions = index_range(
                            &height_to_first_tx_index_vec,
                            offset,
                            offset + 1,
                            tx_count,
                        );
                        let rel_start = transactions.start - batch_tx_range.start;
                        let rel_end = transactions.end - batch_tx_range.start;
                        let txs = TxCounts {
                            first: TxIndex::from(transactions.start),
                            inputs: &batch_in_counts[rel_start..rel_end],
                            outputs: &batch_out_counts[rel_start..rel_end],
                        };
                        let output_range = batch.block_outputs(height);
                        // Omit this block's coinbase, including coinbase-only blocks.
                        let input_range = batch.block_spends(height);
                        let mut blocks = ShardBlocks::default();
                        let direct_reuse = for_each_addr_in_block(
                            txs.input_txs().skip(1),
                            &input_values[input_range.clone()],
                            &input_types[input_range.clone()],
                            &input_indexes[input_range.clone()],
                            &input_heights[input_range],
                            txs.output_txs(),
                            &output_values[output_range.clone()],
                            &output_types[output_range.clone()],
                            &output_indexes[output_range],
                            |ev| {
                                let block =
                                    ev.addr_type.select_mut(&mut blocks[shard_of(ev.type_index)]);
                                block.entries.push(AddrBlockEntry {
                                    type_index: ev.type_index,
                                    tx_count: ev.tx_count,
                                    received: ev.received,
                                    spend_count: ev.spends.len() as u32,
                                });
                                block.spends.extend(ev.spends.iter().map(|s| {
                                    (
                                        TxIndex::new(s.tx_index),
                                        Sats::from(s.value),
                                        prices[s.creation_height as usize],
                                    )
                                }));
                            },
                        );
                        (blocks, direct_reuse)
                    })
                    .collect::<Vec<_>>();
                // Every shard of every type is a lane holding its blocks side by side.
                let block_count = batch.blocks.len();
                let mut lanes = Vec::new();
                lanes.resize_with(
                    SHARDS * AddrTypeId::ALL.len() * block_count,
                    TypeBlock::default,
                );
                let mut direct_reuse = Vec::with_capacity(block_count);
                for (offset, (blocks, count)) in groups.into_iter().enumerate() {
                    let blocks = blocks.into_iter().flat_map(|shard| shard.into_iter());
                    for (lane, (_, block)) in blocks.enumerate() {
                        lanes[lane * block_count + offset] = block;
                    }
                    direct_reuse.push(count);
                }
                (lanes, direct_reuse)
            },
        );
        let block_count = batch.blocks.len();

        // Each address touches only its own state, so every shard of every type runs apart from
        // the same base metrics; cohort changes are logged per block and applied below in order.
        let block_prices = &prices[batch.blocks.clone()];
        let block_years = &years[offset..end_offset];
        let mut base = addr_states.metrics.clone();
        base.reset_per_block();
        let base = &base;
        let mut processed = Vec::new();
        processed.resize_with(lanes.len(), Default::default);
        let ids: Vec<Option<AddressTypeId>> = cache
            .shards_mut()
            .map(|(output_type, addrs, exposed_by)| {
                (output_type, AddrTypeLookup::new(addrs, exposed_by))
            })
            .zip(lanes.chunks_mut(block_count))
            .zip(processed.chunks_mut(block_count))
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|(((output_type, mut lookup), blocks), processed)| {
                let id = AddressTypeId::from_output_type(output_type);
                let member = id.map(|id| *id.select(&base.types));
                process_shard(
                    output_type,
                    &mut lookup,
                    blocks,
                    batch.blocks.start,
                    block_prices,
                    block_years,
                    &year_starts,
                    member,
                    &lost,
                    processed,
                );
                id
            })
            .collect();

        // The transaction that exposed each address is known once every shard is done.
        let cache_ref: &AddrCache = cache;
        let batch_in_counts = batch_tx_in_counts.as_slice();
        let batch_out_counts = batch_tx_out_counts.as_slice();
        let outflows = batch
            .blocks
            .clone()
            .into_par_iter()
            .map(|height| {
                let offset = height - start_usize;
                let transactions = index_range(
                    &height_to_first_tx_index_vec,
                    offset,
                    offset + 1,
                    tx_count,
                );
                let rel_start = transactions.start - batch_tx_range.start;
                let rel_end = transactions.end - batch_tx_range.start;
                let txs = TxCounts {
                    first: TxIndex::from(transactions.start),
                    inputs: &batch_in_counts[rel_start..rel_end],
                    outputs: &batch_out_counts[rel_start..rel_end],
                };
                Outflow::of_block(height, batch, columns, &txs, cache_ref)
            })
            .collect::<Vec<_>>();

        // The next batch's shards start from this one's last counters: set now, from each lane's
        // state after its last block; the per-block values and bands follow beside it.
        let mut last = base.clone();
        for (id, blocks) in ids.iter().zip(processed.chunks(block_count)) {
            if let (Some(id), (_, Some(member))) = (*id, &blocks[block_count - 1]) {
                last.add_member_delta(id, *member, base);
            }
        }
        addr_states.metrics = last;
        pending = Some(PendingApply {
            first_height: batch.blocks.start,
            base: base.clone(),
            ids,
            processed,
            direct_reuse,
            outflows,
        });

        if cache.len() >= MAX_CACHED_ADDRS {
            next = batch.blocks.end;
            return Ok(ControlFlow::Break(()));
        }
        Ok(ControlFlow::Continue(()))
    })?;

    if let Some(pending) = pending {
        pending.apply(
            &mut vecs.all,
            &mut vecs.types,
            &mut vecs.exposure,
            &mut vecs.balances,
            &mut vecs.direct_reuse,
            &mut addr_states.amount_range,
            &mut addr_states.tables,
            prices,
        );
    }
    Ok(next)
}

/// Process `blocks` until the address cache is full, flush, and return the next height. The
/// protected `tail` is written with its undo, and its address state stays staged until the
/// update's publication: at most a few blocks' changes, while the bulk of a catch-up writes its
/// state at once (address stats answer 503 until such an update publishes).
pub fn process_chunk(
    vecs: &mut Vecs,
    addr_states: &mut AddrStates,
    env: ReplayEnv<'_>,
    workspace: &mut Workspace<'_>,
    blocks: Range<usize>,
    tail: bool,
) -> Result<usize> {
    let exit = env.exit;
    let end_usize = blocks.end;
    let state_readers = AddrReaders::new(&vecs.state);
    let Workspace {
        columns,
        addresses: cache,
    } = workspace;
    let next = run_blocks(
        vecs,
        addr_states,
        env,
        columns,
        cache,
        &state_readers,
        blocks,
    )?;
    drop(state_readers);
    let last_height = Height::from(next - 1);
    let _lock = exit.lock();
    let finished = tail && next == end_usize;
    // A failure before the state is written leaves its changed buffers for the next update to discard.
    let unpublished = vecs.unpublished_state.insert(UnpublishedState {
        stamp: Stamp::from(last_height),
        with_changes: tail,
        changed: finished.then(Changed::new),
        published: false,
        tables: Some(addr_states.tables.clone()),
    });
    cache.flush_into(&mut vecs.state, unpublished.changed.as_mut())?;
    // Every write of the tail keeps its changes, so a reorg can roll back across early flushes.
    write(vecs, addr_states, last_height, tail, finished)?;
    if !finished {
        vecs.db.flush();
    }

    Ok(next)
}

/// Apply one shard of an address type's blocks in order: per block its transaction counts,
/// receives, then spends (the block-level convention the README states). `member` is the type's
/// counters (none for P2A) the shard starts from. Writes each block's cohort changes and the
/// member after it to `processed`, and each hidden address's exposing transaction to `exposed_by`.
#[allow(clippy::too_many_arguments)]
fn process_shard(
    output_type: OutputType,
    lookup: &mut AddrTypeLookup<'_>,
    blocks: &mut [TypeBlock],
    first_height: usize,
    prices: &[Cents],
    years: &[usize],
    year_starts: &[Height],
    mut member: Option<MemberState>,
    lost: &[Lost],
    processed: &mut [(CohortLog, Option<MemberState>)],
) {
    let lost = if output_type == OutputType::P2PK65 {
        lost
    } else {
        &[]
    };
    for (height, (((block, &price), &year), processed)) in (first_height..)
        .zip(blocks.iter_mut().zip(prices).zip(years).zip(processed))
    {
        let calendar = Calendar {
            height: Height::from(height),
            year,
            starts: year_starts,
        };
        let TypeBlock { entries, spends } = mem::take(block);
        if let Some(member) = &mut member {
            member.reset_per_block();
        }
        let is_genesis = genesis_output(calendar.height).is_some();
        let mut cohorts = CohortLog::with_capacity(entries.len() + spends.len());
        let mut spend_cursor = 0usize;
        for entry in entries {
            lookup.add_tx_count(entry.type_index, entry.tx_count);
            let addr_spends = &spends[spend_cursor..spend_cursor + entry.spend_count as usize];
            spend_cursor += entry.spend_count as usize;
            // The genesis output never enters the UTXO set: its address is seen in the block and
            // paid nothing, after `add_tx_count` gives it the record every new address takes.
            // Only the address API adds the output back (`Query::addr`).
            let received = (!is_genesis).then_some(entry.received).flatten();
            if let Some(summary) = received {
                let exposed = lookup.with_receive(entry.type_index, |addr_data, status| {
                    apply_receive(
                        addr_data,
                        status,
                        &summary,
                        &mut cohorts,
                        price,
                        output_type,
                        member.as_mut(),
                        &calendar,
                    )
                });
                if !exposed {
                    lookup.still_hidden(entry.type_index);
                }
            }
            if !addr_spends.is_empty() {
                let also_received = received.is_some();
                let was_exposed = lookup.with_send(entry.type_index, |addr_data| {
                    let was_exposed = addr_data.is_pubkey_exposed(output_type);
                    for (i, &(_, value, prev_price)) in addr_spends.iter().enumerate() {
                        apply_send(
                            addr_data,
                            value,
                            prev_price,
                            i == 0,
                            also_received,
                            &mut cohorts,
                            price,
                            output_type,
                            member.as_mut(),
                            &calendar,
                        );
                    }
                    was_exposed
                });
                if !was_exposed {
                    lookup.exposed_by(entry.type_index, addr_spends[0].0);
                }
            }
        }
        debug_assert_eq!(spend_cursor, spends.len());
        // The duplicate coinbase pays the overwritten output's address in this block, so by now
        // the address is in this shard's map exactly when the shard owns it.
        for lost in lost.iter().filter(|lost| lost.height == height) {
            if !lookup.contains(lost.type_index) {
                continue;
            }
            lookup.with_send(lost.type_index, |addr_data| {
                apply_lost(
                    addr_data,
                    lost.value,
                    lost.creation_price,
                    &mut cohorts,
                    output_type,
                    member.as_mut(),
                    &calendar,
                );
            });
        }
        *processed = (cohorts, member);
    }
}
