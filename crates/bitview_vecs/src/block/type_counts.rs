use std::ops::Range;

use bitview_compute::{WRITE_INTERVAL, par_waves, prepare_computed, write_locked};
use bitview_primitives::Count;
use bitview_error::{OptionData, Result};
use bitview_exit::Exit;
use bitview_primitives::{Height, TxIndex, Version};
use vecdb::{AnyStoredVec, ReadableVec, VecIndex};

use crate::CumulativeSource;

/// A member's position among the `N` counters, and its cumulative entry and transaction counts.
type TypeCountTarget<'a> = (
    usize,
    &'a mut CumulativeSource<Count>,
    &'a mut CumulativeSource<Count>,
);

/// Compute cumulative entry and transaction counts for the selected output
/// types from the indexer's transaction layout. Inputs skip coinbase
/// transactions; outputs include them.
///
/// `open_starts(first_tx, tx_end)` yields each transaction's first entry index
/// in `[first_tx, tx_end)`; `open_types(first_entry, entry_end)` returns a
/// scanner that consumes one transaction's entry count, adding each entry to
/// `entries[slot]` and returning the bitmask of slots touched (`None` advances
/// past the entries without counting). A transaction counts once per member,
/// whatever the member's entries.
#[allow(clippy::too_many_arguments)]
pub fn compute_type_counts<'a, S, F, const N: usize>(
    targets: impl IntoIterator<Item = TypeCountTarget<'a>>,
    first_tx_index: &impl ReadableVec<Height, TxIndex>,
    txid_len: usize,
    entries_len: usize,
    max_from: Height,
    version: Version,
    coinbase: CoinbasePolicy,
    open_starts: impl Fn(usize, usize) -> S + Sync,
    open_types: impl Fn(usize, usize) -> F + Sync,
    exit: &Exit,
) -> Result<()>
where
    S: Iterator<Item = usize>,
    F: FnMut(usize, Option<&mut [u64; N]>) -> u16,
{
    const { assert!(N <= u16::BITS as usize, "type bitmask requires N <= 16") };

    let end = first_tx_index.len();
    let mut targets: Vec<_> = targets.into_iter().collect();
    let skip = prepare_computed(
        stored_vecs(&mut targets).collect::<Vec<_>>(),
        version,
        usize::from(max_from).min(end),
        exit,
    )?;
    if skip >= end || targets.is_empty() {
        return Ok(());
    }

    let mut height = skip;
    let first_transactions = first_tx_index.collect_range_at(skip, end);
    let total = first_transactions.len();
    let mut push_block = |aggregate: BlockAggregate<N>| -> Result<()> {
        for (slot, entries, txs) in &mut targets {
            entries.push_block(Count::from(aggregate.entries_per_type[*slot]));
            txs.push_block(Count::from(aggregate.txs_per_type[*slot]));
        }
        height += 1;
        if height.is_multiple_of(WRITE_INTERVAL) {
            write_locked(stored_vecs(&mut targets), exit)?;
        }
        Ok(())
    };

    par_waves(
        total,
        |rel| -> Result<Vec<BlockAggregate<N>>> {
            let chunk_txs = &first_transactions[rel.start..rel.end];
            let chunk_tx_end = first_transactions
                .get(rel.end)
                .map_or(txid_len, |v| v.to_usize());
            let chunk_entries_end = if chunk_tx_end < txid_len {
                open_starts(chunk_tx_end, chunk_tx_end + 1).next().data()?
            } else {
                entries_len
            };
            let mut aggregates = Vec::with_capacity(chunk_txs.len());
            walk_chunk(
                chunk_txs,
                chunk_tx_end,
                chunk_entries_end,
                coinbase,
                &open_starts,
                &open_types,
                |aggregate| {
                    aggregates.push(aggregate);
                    Ok(())
                },
            )?;
            Ok(aggregates)
        },
        |aggregates| {
            for aggregate in aggregates {
                push_block(aggregate)?;
            }
            Ok(())
        },
    )?;

    write_locked(stored_vecs(&mut targets), exit)
}

fn walk_chunk<S, F, const N: usize>(
    first_transactions: &[TxIndex],
    transactions_end: usize,
    entries_end: usize,
    coinbase: CoinbasePolicy,
    open_starts: &impl Fn(usize, usize) -> S,
    open_types: &impl Fn(usize, usize) -> F,
    store: impl FnMut(BlockAggregate<N>) -> Result<()>,
) -> Result<()>
where
    S: Iterator<Item = usize>,
    F: FnMut(usize, Option<&mut [u64; N]>) -> u16,
{
    let first_tx = first_transactions
        .first()
        .expect("block range is nonempty")
        .to_usize();
    let mut starts = open_starts(first_tx, transactions_end);
    let first_entry = starts.next().data()?;
    walk_blocks(
        first_transactions,
        transactions_end,
        first_entry..entries_end,
        starts,
        coinbase,
        open_types(first_entry, entries_end),
        store,
    )
}

fn stored_vecs<'a>(
    targets: &'a mut [TypeCountTarget<'_>],
) -> impl Iterator<Item = &'a mut dyn AnyStoredVec> {
    targets
        .iter_mut()
        .flat_map(|(_, entries, txs)| [entries.stored_mut(), txs.stored_mut()])
}

struct BlockAggregate<const N: usize> {
    entries_per_type: [u64; N],
    txs_per_type: [u64; N],
}

/// Whether to include the first transaction in each block.
#[derive(Clone, Copy)]
pub enum CoinbasePolicy {
    Include,
    Skip,
}

/// Scan contiguous transaction entries in block order.
///
/// `next_entries` yields the remaining transaction starts after `entries.start`;
/// `entries.end` closes the last transaction. `scan_entries` consumes each
/// transaction's entries, adding into `entries_per_type` and returning the bitmask
/// of touched slots when given `Some`, or skipping coinbase entries when given `None`.
/// The caller owns the source cursors.
#[inline]
fn walk_blocks<const N: usize>(
    first_transactions: &[TxIndex],
    transactions_end: usize,
    entries: Range<usize>,
    mut next_entries: impl Iterator<Item = usize>,
    coinbase: CoinbasePolicy,
    mut scan_entries: impl FnMut(usize, Option<&mut [u64; N]>) -> u16,
    mut store: impl FnMut(BlockAggregate<N>) -> Result<()>,
) -> Result<()> {
    let mut previous = entries.start;
    let mut next_count = |tx: usize| -> Result<usize> {
        let end = if tx + 1 < transactions_end {
            next_entries.next().data()?
        } else {
            entries.end
        };
        let count = end - previous;
        previous = end;
        Ok(count)
    };
    for (offset, first_tx) in first_transactions.iter().enumerate() {
        let first = first_tx.to_usize();
        let end = first_transactions
            .get(offset + 1)
            .map(|v| v.to_usize())
            .unwrap_or(transactions_end);
        let start = match coinbase {
            CoinbasePolicy::Include => first,
            CoinbasePolicy::Skip => {
                scan_entries(next_count(first)?, None);
                first + 1
            }
        };
        let mut entries_per_type = [0u64; N];
        let mut txs_per_type = [0u64; N];
        for tx in start..end {
            let mut mask = scan_entries(next_count(tx)?, Some(&mut entries_per_type));
            while mask != 0 {
                let slot = mask.trailing_zeros() as usize;
                txs_per_type[slot] += 1;
                mask &= mask - 1;
            }
        }
        store(BlockAggregate {
            entries_per_type,
            txs_per_type,
        })?;
    }
    Ok(())
}
