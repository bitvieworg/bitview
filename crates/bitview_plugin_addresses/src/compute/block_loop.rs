use std::{
    mem,
    ops::{ControlFlow, Range},
};

use bitview_cohort::{AddressType, AddressTypeId, AmountRange};
use bitview_distribution::readers::{BatchColumns, BlockBounds, ColumnReaders};
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{AddrTypeId, ByAddrType, Count, TypeIndex};
use bitview_vecs::PerBlockCumulativeRolling;
use bitview_plugin::Progress;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, OutputType};
use rayon::prelude::*;
use tracing::info;
use vecdb::{ReadableVec, Stamp, VecIndex, unlikely};

use super::{AddrReaders, Workspace};
use crate::{
    Vecs,
    addr::{AddrMetricsState, AddressVecs, Calendar, Changed, MemberState, SHARDS, shard_of},
    balance::Balances,
    block::{
        AddrBlockEntry, AddrCache, AddrTypeLookup, EventContext, GroupScratch, NONE_YET, Outflow,
        ShardBlocks, TypeBlock, apply_events, for_each_addr_in_block,
    },
    compute::write::{UnpublishedState, write},
    exposure::Exposure,
    state::{AddrCohortState, AddrStates, BalanceTables, CohortLog, Held},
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
        year_starts: &[Height],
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
                    cohorts.apply_to(amount_range, tables, id, year_starts);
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
                tables.breakdown.total(),
                Held::by_all(&root, amount_range),
                "the breakdown holds what every funded address does at {height}"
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
    pub progress: &'a Progress,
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
        progress: _,
    } = env;
    let start_usize = blocks.start;
    let end_usize = blocks.end;

    let (years, year_starts) = collect_years(mappings, blocks.clone());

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
            output_types,
            output_indexes,
            input_types,
            input_indexes,
            ..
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
                        &year_starts,
                    );
                }
            },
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

                // Group each block's outputs and inputs by address, blocks in parallel.
                let groups = batch
                    .blocks
                    .clone()
                    .into_par_iter()
                    .map_init(GroupScratch::default, |scratch, height| {
                        let mut blocks = ShardBlocks::default();
                        let direct_reuse =
                            for_each_addr_in_block(height, batch, columns, scratch, |ev| {
                                let block = ev
                                    .addr_type
                                    .select_mut(&mut blocks[shard_of(ev.type_index)]);
                                block.entries.push(AddrBlockEntry {
                                    type_index: ev.type_index,
                                    tx_count: ev.tx_count,
                                    first_spend: ev.first_spend,
                                    event_count: ev.events.len() as u32,
                                });
                                block.events.extend_from_slice(ev.events);
                            });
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
                    prices,
                    block_years,
                    &year_starts,
                    member,
                    processed,
                );
                id
            })
            .collect();

        // The transaction that exposed each address is known once every shard is done.
        let cache_ref: &AddrCache = cache;
        let outflows = batch
            .blocks
            .clone()
            .into_par_iter()
            .map(|height| Outflow::of_block(height, batch, columns, cache_ref))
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
            &year_starts,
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

    Ok(next)
}

/// Applies one shard of an address type's blocks in order. `prices` are from genesis; `member` is
/// the type's counters (none for P2A) the shard starts from. Writes each block's cohort changes and
/// the member after it to `processed`, and each hidden address's exposing transaction to `lookup`.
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
    processed: &mut [(CohortLog, Option<MemberState>)],
) {
    for (height, ((block, &year), processed)) in
        (first_height..).zip(blocks.iter_mut().zip(years).zip(processed))
    {
        let context = EventContext {
            output_type,
            calendar: Calendar {
                height: Height::from(height),
                year,
                starts: year_starts,
            },
            prices,
        };
        let TypeBlock { entries, events } = mem::take(block);
        if let Some(member) = &mut member {
            member.reset_per_block();
        }
        let mut cohorts = CohortLog::with_capacity(entries.len(), events.len());
        let mut events = events.as_slice();
        for entry in entries {
            let (addr_events, rest) = events.split_at(entry.event_count as usize);
            events = rest;
            let addr = lookup.addr(entry.type_index);
            let was_exposed = addr.is_pubkey_exposed(output_type);
            apply_events(
                addr,
                entry.tx_count,
                addr_events,
                &context,
                member.as_mut(),
                &mut cohorts,
            );
            if !was_exposed {
                lookup.exposed_by(entry.type_index, entry.first_spend.unwrap_or(NONE_YET));
            }
        }
        debug_assert!(events.is_empty());
        *processed = (cohorts, member);
    }
}
