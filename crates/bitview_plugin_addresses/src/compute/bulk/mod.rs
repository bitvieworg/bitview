mod deltas;
mod pass1;
mod pass2;
mod spool;

use std::{
    collections::{BTreeMap, VecDeque},
    fs::File,
    io,
    sync::mpsc,
    thread,
    time::Instant,
};

use bitview_cohort::{AddressTypeId, AmountRange};
use bitview_compute::WRITE_INTERVAL;
use bitview_distribution::readers::ColumnReaders;
use bitview_primitives::{AddrTypeId, ByAddrType};
use bitview_plugin::Step;
use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_primitives::{Height, Sats};
use parking_lot::Mutex;
use rayon::prelude::*;
use tracing::info;
use vecdb::{AnyVec, ReadableVec, Stamp, VecIndex, free_space, unlikely};

use crate::{
    Vecs,
    addr::{AddressVecs, MemberState, YearSats},
    compute::{
        ReplayEnv,
        block_loop::collect_years,
        write::{UnpublishedState, write},
    },
    room,
    state::{AddrCohortState, AddrStates, BalanceTables, Breakdown, ExposedBalances, Held},
};

use deltas::{
    EXPOSED_READ_BUF_BYTES, ExposedSliceAcc, MemberBlockDelta, SLICE_LEN, SharedSliceDeltas,
    TimeSliceSpools, read_exposed_file,
};
use pass1::{Pass1Output, run_pass1};
use pass2::{Pass2Context, replay_partition};
use spool::PART_LEN;

/// Maximum partitions replayed concurrently in Pass 2 (`PartitionStore` working sets).
const MAX_PASS2_WORKERS: usize = 12;
/// Maximum in-flight + out-of-order compacted `BulkPartitionState`s awaiting sequential state
/// writes (`<= 20` buffered compacted states beyond 12 active workers). Peak RSS is measured on m6-1.
const MAX_PASS2_PENDING: usize = 32;

/// Groups all storage `AddrTypeId`s by their analytics `AddressTypeId` (`None` for P2A) so one
/// `slice_type_deltas` buffer (~277 MiB) is reused across all analytics types and `P2PK` merges
/// `P2PK65` + `P2PK33`.
fn pass2_groups() -> Vec<(Option<AddressTypeId>, Vec<AddrTypeId>)> {
    let mut groups: Vec<_> = AddressTypeId::ALL
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::once(None))
        .map(|group| {
            let members = AddrTypeId::ALL
                .iter()
                .copied()
                .filter(|id| AddressTypeId::from_output_type(id.output_type()) == group)
                .collect::<Vec<_>>();
            (group, members)
        })
        .collect();
    groups.retain(|(_, members)| !members.is_empty());
    groups
}

fn flush_type_vecs(type_vecs: &mut AddressVecs, exit: &Exit) -> Result<()> {
    {
        let _lock = exit.lock();
        type_vecs
            .block_vecs_mut()
            .collect::<Vec<_>>()
            .into_par_iter()
            .try_for_each(|v| v.write().map(drop))?;
    }
    exit.check()?;
    Ok(())
}

fn slice_len(slice: usize, end_usize: usize) -> usize {
    end_usize.min((slice + 1) * SLICE_LEN) - slice * SLICE_LEN
}

/// From-zero partition-major radix bulk engine over `0..end_usize`:
///
/// 1. **Pass 1 (Chronological stream):** computes `direct_reuse` and `outflows` via a 16-sharded
///    `HashedSpentBits` bitset while radix-partitioning all address events into `PART_LEN`-sized
///    `F_NOCACHE` unlinked tempfiles (room.rs). Where the disk lacks the room, the first partitions alone: Pass 2 runs it again for the rest once they are replayed.
/// 2. **Pass 2 (Partition-major, sliding-window pipeline):** replays each contiguous partition in a
///    direct-indexed `PartitionStore`, writes completed partitions sequentially
///    to `vecs.state` in ascending `type_index` order (unstamped, under `exit.lock()`), flushes
///    each `vecs.types[id]` immediately on group completion, accumulates `all`, `never_spent`,
///    and balance `bands` per-block deltas directly in RAM per slice (~1.86 GB on mainnet), and
///    spools only block-framed (`8 B` compact / `16 B` escape) exposed-balance bin deltas into
///    `SLICE_LEN`-block time-slice tempfiles.
/// 3. **Pass 3 (Chronological series emission):** prefetches the next slice's exposed spool on a
///    double-buffered reader thread while applying in-RAM slice deltas in order, freeing each
///    slice's RAM accumulators as it completes, pushing `all`, `exposure`, `balances`, and
///    `direct_reuse` with periodic `WRITE_INTERVAL` flushes, then stamping and publishing
///    `vecs.state`, `caps`, and `tables` atomically under `exit.lock()`.
///
/// Clean exit (Ctrl+C) mid-pass leaves `checkpoint_len() == 0` (restarting cleanly from 0 on next
/// launch) and unlinks all tempfiles automatically.
pub fn process_bulk_from_zero(
    vecs: &mut Vecs,
    addr_states: &mut AddrStates,
    env: ReplayEnv<'_>,
    columns: &mut ColumnReaders<'_>,
    end_usize: usize,
) -> Result<()> {
    let ReplayEnv {
        indexer,
        mappings,
        prices,
        exit,
        progress,
    } = env;
    debug_assert!(end_usize > 0);
    let total_started = Instant::now();
    info!("Addresses bulk from zero (partition-major radix): 0..{end_usize}");

    let addrs = &indexer.vecs().addrs;
    macro_rules! end_totals {
        ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
            ByAddrType {
                $($field: addrs
                    .$field
                    .first_index
                    .collect_one_at(end_usize)
                    .map_or_else(|| addrs.$field.bytes.len(), VecIndex::to_usize),)+
            }
        };
    }
    let totals = bitview_primitives::with_address_storage_types!(end_totals);
    let (years, year_starts) = collect_years(mappings, 0..end_usize);

    // (The files are taken in the order of the types, whatever groups them.)
    debug_assert!(pass2_groups().iter().flat_map(|(_, ids)| ids).eq(AddrTypeId::ALL));

    let dir = vecs.db.path().to_owned();
    {
        // What a run that was stopped left goes back to the disk first.
        let _lock = exit.lock();
        vecs.db.compact()?;
    }
    room::ask(room::rows(indexer), &dir, room::REPLACED, room::WHY)?;
    // For the start page: the share done, by the seconds that a reading of the chain, the replay and the series took on
    // an Apple M6 at block 981,335.
    let readings = room::readings(indexer, free_space(&dir)?);
    let told = |read: f32, replayed: f32, written: f32| {
        let done = read * 69.0 + replayed * 52.0 + written * 8.0;
        progress.set_step(Step::Addresses, (done / (readings * 69.0 + 52.0 + 8.0)).min(0.99));
    };

    // Pass 1: chronological stream -> `direct_reuse`, `outflows`, and per-partition event spools, in partition order.
    let Pass1Output {
        direct_reuse,
        outflows,
        mut spools,
    } = run_pass1(&dir, &totals, env, columns, end_usize, 0, |read| told(read, 0.0, 0.0))?;
    let all_parts: usize = totals.values().map(|total| total.div_ceil(PART_LEN)).sum();
    let (mut parts_taken, mut read_through) = (0usize, 1.0);
    // The next partition's: the chain is read again where the last reading had no room for it.
    let mut take_spool = |spools: &mut VecDeque<File>| -> Result<File> {
        if spools.is_empty() {
            let replayed = parts_taken as f32 / all_parts as f32;
            *spools = run_pass1(&dir, &totals, env, columns, end_usize, parts_taken, |read| {
                told(read_through + read, replayed, 0.0);
            })?
            .spools;
            read_through += 1.0;
        }
        parts_taken += 1;
        told(read_through, parts_taken as f32 / all_parts as f32, 0.0);
        Ok(spools.pop_front().expect("a reading keeps a partition"))
    };

    // Pass 2: partition-major replay, ordered writes to `vecs.state`, and `vecs.types`.
    let pass2_started = Instant::now();
    let total_addrs: usize = totals.values().copied().sum();
    {
        let _lock = exit.lock();
        vecs.state.stable().write().unset();
        // Roughly 1 in 25 mainnet addresses remains funded at tip; reserve 1/24 to avoid
        // reallocating the funded sidecar during sequential bulk appends.
        vecs.state.reserve_bulk(&totals, total_addrs / 24)?;
    }
    exit.check()?;

    let num_slices = end_usize.div_ceil(SLICE_LEN);
    let time_slices = TimeSliceSpools::new(vecs.db.path(), num_slices)?;
    let mut slice_type_deltas: Vec<Mutex<Vec<MemberBlockDelta>>> = (0..num_slices)
        .map(|s| Mutex::new(vec![MemberBlockDelta::ZERO; slice_len(s, end_usize)]))
        .collect();
    let mut slice_all_deltas: Vec<Vec<MemberBlockDelta>> = (0..num_slices)
        .map(|s| vec![MemberBlockDelta::ZERO; slice_len(s, end_usize)])
        .collect();
    let slice_shared_deltas: Vec<Mutex<SharedSliceDeltas>> = (0..num_slices)
        .map(|s| Mutex::new(SharedSliceDeltas::new(slice_len(s, end_usize))))
        .collect();
    let mut global_breakdown = Breakdown::default();
    let max_workers = rayon::current_num_threads().clamp(1, MAX_PASS2_WORKERS);

    for (addr_type_opt, storage_ids) in pass2_groups() {
        if addr_type_opt.is_some() {
            slice_type_deltas.par_iter_mut().for_each(|slice| {
                slice.get_mut().fill(MemberBlockDelta::ZERO);
            });
        }

        let ctx = Pass2Context {
            prices,
            years: &years,
            year_starts: &year_starts,
            slice_type_deltas: &slice_type_deltas,
            slice_shared_deltas: &slice_shared_deltas,
            time_slices: &time_slices,
        };

        for storage_id in storage_ids {
            let total = *storage_id.select(&totals);
            let num_parts = total.div_ceil(PART_LEN);
            if num_parts == 0 {
                continue;
            }
            if num_parts == 1 || rayon::current_num_threads() <= 1 {
                for local_part in 0..num_parts {
                    let part_len = (total - local_part * PART_LEN).min(PART_LEN);
                    let file = take_spool(&mut spools)?;
                    let (state, breakdown) =
                        replay_partition(storage_id, local_part, part_len, file, &ctx)?;
                    if let Some(bd) = breakdown {
                        global_breakdown.add_assign(&bd);
                    }
                    {
                        let _lock = exit.lock();
                        vecs.state.write_bulk_partitions(storage_id, vec![state])?;
                    }
                    exit.check()?;
                }
                continue;
            }

            struct PanicGuard<T>(Option<mpsc::Sender<Option<T>>>);
            impl<T> Drop for PanicGuard<T> {
                fn drop(&mut self) {
                    if let Some(tx) = self.0.take() {
                        let _ = tx.send(None);
                    }
                }
            }

            let (tx, rx) = mpsc::channel();
            let mut tx = Some(tx);
            let mut pending = BTreeMap::new();
            let mut next_submit = 0usize;
            let mut next_write = 0usize;
            let mut active = 0usize;

            rayon::in_place_scope(|scope| -> Result<()> {
                while next_write < num_parts {
                    while next_submit < num_parts
                        && active < max_workers
                        && pending.len() + active < MAX_PASS2_PENDING
                        // (Another reading needs the room of the partitions under way.)
                        && (!spools.is_empty() || pending.len() + active == 0)
                    {
                        let local_part = next_submit;
                        next_submit += 1;
                        active += 1;
                        let part_len = (total - local_part * PART_LEN).min(PART_LEN);
                        let file = take_spool(&mut spools)?;
                        let mut guard =
                            PanicGuard(Some(tx.as_ref().expect("pass2 sender live").clone()));
                        let ctx = &ctx;
                        scope.spawn(move |_| {
                            let res = replay_partition(storage_id, local_part, part_len, file, ctx);
                            if let Some(worker_tx) = guard.0.take() {
                                let _ = worker_tx.send(Some((local_part, res)));
                            }
                        });
                    }
                    if next_submit == num_parts {
                        tx = None;
                    }

                    let Some((done_part, res)) = rx.recv().expect("pass2 worker channel closed")
                    else {
                        // A worker panicked: exit the loop so `in_place_scope` propagates it.
                        return Ok(());
                    };
                    active -= 1;
                    pending.insert(done_part, res?);

                    let mut ready_states = Vec::new();
                    while let Some((state, breakdown)) = pending.remove(&next_write) {
                        if let Some(bd) = breakdown {
                            global_breakdown.add_assign(&bd);
                        }
                        ready_states.push(state);
                        next_write += 1;
                    }
                    if !ready_states.is_empty() {
                        {
                            let _lock = exit.lock();
                            vecs.state.write_bulk_partitions(storage_id, ready_states)?;
                        }
                        exit.check()?;
                    }
                }
                Ok(())
            })?;
        }

        if let Some(addr_type_id) = addr_type_opt {
            // Fold this type's per-block deltas into `slice_all_deltas` for Pass 3's `all`.
            slice_all_deltas
                .par_iter_mut()
                .zip(slice_type_deltas.par_iter_mut())
                .for_each(|(all_slice, type_mutex)| {
                    let src_slice = type_mutex.get_mut();
                    for (dst, src) in all_slice.iter_mut().zip(src_slice.as_slice()) {
                        if !src.is_zero() {
                            dst.add_assign(src);
                        }
                    }
                });

            // Prefix-sum and flush this type's series in chronological order.
            let mut running = MemberState::default();
            let mut blocks_since_flush = 0usize;
            let type_vecs = addr_type_id.select_mut(&mut vecs.types);
            for (slice_idx, slice_mutex) in slice_type_deltas.iter_mut().enumerate() {
                let deltas = slice_mutex.get_mut();
                let h_start = slice_idx * SLICE_LEN;
                for (h_off, delta) in deltas.iter().enumerate() {
                    delta.apply_to(&mut running, YearSats::default());
                    type_vecs.push(&running);
                    blocks_since_flush += 1;
                    if blocks_since_flush >= WRITE_INTERVAL && h_start + h_off + 1 < end_usize {
                        flush_type_vecs(type_vecs, exit)?;
                        blocks_since_flush = 0;
                    }
                }
            }
            flush_type_vecs(type_vecs, exit)?;
            *addr_type_id.select_mut(&mut addr_states.metrics.types) = running;
        }
    }

    drop(slice_type_deltas);
    drop(spools);
    let exposed_files = time_slices.into_files()?;
    info!(
        "Addresses bulk Pass 2 (partitions + state + types) finished in {:.2?}",
        pass2_started.elapsed()
    );

    // Pass 3: merge in-RAM slice deltas with double-buffered exposed spools and emit `all`,
    // `exposure`, `balances`, `direct_reuse`.
    let pass3_started = Instant::now();
    let mut all_member = MemberState::default();
    let mut exposed_supply = Sats::ZERO;
    let mut amount_range = AmountRange::<AddrCohortState>::default();
    let mut exposed_balances = ExposedBalances::default();
    let mut blocks_since_flush = 0usize;

    thread::scope(|scope| -> Result<()> {
        let (ready_tx, ready_rx) = mpsc::sync_channel::<io::Result<ExposedSliceAcc>>(1);
        let (free_tx, free_rx) = mpsc::sync_channel::<ExposedSliceAcc>(2);
        let _ = free_tx.send(ExposedSliceAcc::new());
        let _ = free_tx.send(ExposedSliceAcc::new());

        scope.spawn(move || {
            let mut read_buf = vec![0u8; EXPOSED_READ_BUF_BYTES];
            for (slice_idx, file) in exposed_files.into_iter().enumerate() {
                if exit.is_shutting_down() {
                    break;
                }
                let Ok(mut acc) = free_rx.recv() else {
                    break;
                };
                let len = slice_len(slice_idx, end_usize);
                let res = read_exposed_file(file, len, &mut acc, &mut read_buf).map(|()| acc);
                let is_err = res.is_err();
                if ready_tx.send(res).is_err() || is_err {
                    break;
                }
            }
        });

        for (slice_idx, (all_slice, shared_mutex)) in slice_all_deltas
            .into_iter()
            .zip(slice_shared_deltas)
            .enumerate()
        {
            exit.check()?;
            let mut slice_exposed = match ready_rx.recv() {
                Ok(Ok(acc)) => acc,
                Ok(Err(err)) => return Err(err.into()),
                Err(_) => {
                    exit.check()?;
                    return Err(io::Error::other("exposed slice reader exited unexpectedly").into());
                }
            };
            let SharedSliceDeltas { never_spent, bands } = shared_mutex.into_inner();
            let h_start = slice_idx * SLICE_LEN;
            let len = all_slice.len();

            for h_off in 0..len {
                let height = h_start + h_off;
                if unlikely(height.is_multiple_of(100)) {
                    info!("Computing address metrics at block {height}...");
                }
                all_slice[h_off].apply_to(&mut all_member, never_spent[h_off]);
                bands[h_off].apply_to(&mut amount_range);
                slice_exposed.drain_block_into(h_off, &mut exposed_balances);

                vecs.all.push(&all_member);
                debug_assert_eq!(
                    exposed_balances.totals().1,
                    u64::from(all_member.exposed.supply),
                    "the exposed balances hold the exposed supply at {height}"
                );
                let ranking = exposed_balances.ranking(all_member.exposed.supply);
                vecs.exposure.push(
                    &all_member,
                    exposed_supply,
                    outflows[height],
                    ranking,
                    prices[height],
                );
                exposed_supply = all_member.exposed.supply;
                vecs.balances.push(&amount_range, prices[height]);
                vecs.direct_reuse.push_block(direct_reuse[height]);
                amount_range
                    .iter_mut()
                    .for_each(|state| state.inner.reset_block());

                blocks_since_flush += 1;
                if blocks_since_flush >= WRITE_INTERVAL && height + 1 < end_usize {
                    info!("Addresses bulk from zero: series flush at {}", height + 1);
                    {
                        let _lock = exit.lock();
                        vecs.loop_vecs_mut()
                            .try_for_each(|v| v.write().map(drop))?;
                    }
                    blocks_since_flush = 0;
                    exit.check()?;
                }
            }

            #[cfg(debug_assertions)]
            assert!(slice_exposed.is_empty());
            let _ = free_tx.send(slice_exposed);
            told(readings, 1.0, (h_start + len) as f32 / end_usize as f32);
        }

        Ok(())
    })?;

    // Once a sync, so in release too: each total was summed a second way.
    if global_breakdown.total() != Held::by_all(&all_member, &amount_range) {
        return Err(Error::Internal(
            "the breakdown doesn't hold every funded address, its outputs and the address supply",
        ));
    }
    let types = addr_states.metrics.all();
    if all_member.funded != types.funded
        || all_member.empty != types.empty
        || all_member.supply != types.supply
        || all_member.exposed.supply != types.exposed.supply
    {
        return Err(Error::Internal(
            "the address totals differ from the sum of the address types",
        ));
    }

    addr_states.amount_range = amount_range;
    addr_states.tables = BalanceTables {
        exposed: exposed_balances,
        breakdown: global_breakdown,
    };

    info!(
        "Addresses bulk Pass 3 (series emission) finished in {:.2?}",
        pass3_started.elapsed()
    );

    exit.check()?;
    let last_height = Height::from(end_usize - 1);
    let _lock = exit.lock();
    vecs.unpublished_state = Some(UnpublishedState {
        stamp: Stamp::from(last_height),
        with_changes: false,
        changed: None,
        published: false,
        tables: Some(addr_states.tables.clone()),
    });
    write(vecs, addr_states, last_height, false, false)?;
    progress.end_step();
    info!(
        "Addresses bulk from zero finished 0..{end_usize} in {:.2?}",
        total_started.elapsed()
    );
    Ok(())
}
