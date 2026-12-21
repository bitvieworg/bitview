use std::cmp::Ordering;

use bitview_compute::{prepare_computed, write_chunks};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_blocks::Vecs as BlocksVecs;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mining::Vecs as MiningVecs;
use bitview_plugin_transactions::Vecs as TransactionsVecs;
use bitview_primitives::{AddrHash, Count, Lengths, PoolSlug};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{AddressBytes, CoinbaseTag, Height, OutputType, TxIndex};
use rayon::prelude::{
    IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator, ParallelSlice,
    ParallelSliceMut,
};
use vecdb::{
    AnyStoredVec, AnyVec, ReadMode, ReadableVec, TypedVec, VecIndex, Version, WritableVec,
};

use crate::{
    Dependencies, Vecs,
    pool_heights::{Column, PoolSnapshot, TOTALS},
};

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let Dependencies {
            indexer,
            blocks,
            transactions,
            mining,
            mappings,
        } = dependencies;
        let exit = context.exit();

        // Blocks and their totals publish together, once both are complete.
        let mut snapshot = self.heights.stage();
        self.compute_pool(indexer, exit, &mut snapshot)?;
        self.fill_totals(blocks, transactions, mining, &mut snapshot);
        self.heights.publish(snapshot);
        let from = indexer.compute_start().height;
        crate::concentration::compute(
            &mut self.concentration,
            &mut self.concentration_grouped,
            &mut self.top_pool,
            &self.block_pool,
            mappings,
            from,
            exit,
        )?;
        crate::template_groups::compute(&mut self.antpool_group, &self.block_pool, from, exit)?;
        self.stratum_v2_tagged.compute_cumulative_transformed(
            from,
            &indexer.vecs().blocks.coinbase_tag,
            |tag| Count::from(tagged_stratum_v2(&tag)),
            exit,
        )
    }
}

/// The coinbase tag holds `Sv2/` in any letter case: the pool's own word that it mined the block over
/// Stratum V2 (sv2blocks.com's rule, without its hand overrides).
fn tagged_stratum_v2(tag: &CoinbaseTag) -> bool {
    tag.as_bytes()
        .windows(4)
        .any(|bytes| bytes.eq_ignore_ascii_case(b"sv2/"))
}

/// A chain-wide running total, read back as each block's value.
trait Running: AnyVec {
    /// Each block's value from `start` to `end`.
    fn block_values_into(&self, start: usize, end: usize, out: &mut Vec<u64>);
}

impl<V> Running for V
where
    V: ReadableVec<Height, V::T> + TypedVec<I = Height>,
    u64: From<V::T>,
{
    fn block_values_into(&self, start: usize, end: usize, out: &mut Vec<u64>) {
        out.clear();
        // One read from the total through the block before (zero before genesis).
        let mut previous = (start == 0).then_some(0);
        self.for_each_range_at(start.saturating_sub(1), end, |total| {
            let total = u64::from(total);
            if let Some(previous) = previous {
                out.push(total - previous);
            }
            previous = Some(total);
        });
    }
}

impl Vecs {
    /// Folds every new block's value of each chain-wide series in `Totals` into its pool's
    /// running totals.
    fn fill_totals(
        &self,
        blocks: &BlocksVecs,
        transactions: &TransactionsVecs,
        mining: &MiningVecs,
        snapshot: &mut PoolSnapshot,
    ) {
        let (coinbase, fees) = (
            &mining.rewards.coinbase.cumulative,
            &mining.rewards.fees.cumulative,
        );
        let locktime = &blocks.coinbase_locktime;
        // Dynamic dispatch is once per source per chunk, not per block.
        let source = |column| -> &dyn Running {
            match column {
                Column::Blocks => unreachable!("block counts are not summed from a source"),
                Column::CoinbaseSats => &coinbase.sats.height,
                Column::CoinbaseCents => &coinbase.cents.height,
                Column::FeeSats => &fees.sats.height,
                Column::FeeCents => &fees.cents.height,
                Column::EmptyBlocks => &blocks.empty_count.cumulative.height,
                Column::Bip54LocktimeBlocks => &locktime.bip54.cumulative.height,
                Column::NonzeroLocktimeBlocks => &locktime.nonzero.cumulative.height,
                Column::Under0p1SatVbTxs => {
                    &transactions
                        .fees
                        .ranges
                        .tx_count_by_fee_rate
                        .under_0p1_sat_vb
                        .cumulative
                        .height
                }
            }
        };
        let version = Column::SUMMED
            .iter()
            .map(|&column| source(column).version())
            .sum();
        let to = Column::SUMMED
            .iter()
            .fold(self.block_pool.len(), |to, &column| {
                to.min(source(column).len())
            });
        // A shorter source re-fills from its end, so no stale total survives.
        let from = snapshot.resume_totals(version, to);
        let mut slugs = Vec::new();
        let mut columns: [Vec<u64>; TOTALS] = Default::default();
        // Bounded chunks: long refills keep little scratch.
        for chunk in write_chunks(from..to) {
            let (start, end) = (chunk.start, chunk.end);
            self.block_pool
                .collect_range_into_at(start, end, &mut slugs);
            // The column selects the reader's slot; a missing or duplicate entry leaves one
            // empty and indexing it below panics.
            for column in Column::SUMMED {
                source(column).block_values_into(start, end, &mut columns[column as usize - 1]);
            }
            let blocks = (0..end - start)
                .map(|i| (slugs[i], std::array::from_fn(|column| columns[column][i])));
            snapshot.append_totals(blocks);
        }
    }

    fn compute_pool(
        &mut self,
        indexer: &Indexer,
        exit: &Exit,
        snapshot: &mut PoolSnapshot,
    ) -> Result<()> {
        let dep_version: Version = [
            indexer.vecs().blocks.coinbase_tag.version(),
            indexer.vecs().transactions.first_tx_index.version(),
            indexer.vecs().transactions.row.version(),
        ]
        .into_iter()
        .sum();
        let min = prepare_computed(
            [&mut self.block_pool],
            dep_version,
            indexer.compute_start().height.to_usize(),
            exit,
        )?;

        let len = indexer.vecs().blocks.coinbase_tag.len();
        let first_tx_indexes = indexer
            .vecs()
            .transactions
            .first_tx_index
            .collect_range_at(min, len);
        let unknown = self.pools.unknown().slug;

        let committed = indexer.stores_lengths()?;
        let bulk_end = committed.height.to_usize().clamp(min, len);
        let bulk_len = bulk_end - min;

        let by_addr = match (bulk_len > 0, bulk_end < len) {
            (false, false) => Vec::new(),
            (false, true) => self.scan_by_addr(indexer, &first_tx_indexes)?,
            (true, has_tail) => {
                let mut by_addr =
                    self.invert_by_addr(indexer, committed, &first_tx_indexes[..bulk_len])?;
                #[cfg(debug_assertions)]
                {
                    let check =
                        self.scan_by_addr(indexer, &first_tx_indexes[bulk_len - 1..bulk_len])?;
                    debug_assert_eq!(
                        by_addr[bulk_len - 1],
                        check[0],
                        "inverted pool lookup diverged at height {}",
                        bulk_end - 1,
                    );
                }
                if has_tail {
                    by_addr.extend(self.scan_by_addr(indexer, &first_tx_indexes[bulk_len..])?);
                }
                by_addr
            }
        };

        let pools = self.pools;
        let coinbase_tags = indexer.vecs().blocks.coinbase_tag.reader();
        let mut pool_slugs = vec![unknown; len - min];
        // mempool.space's order: the first pool in the list that matches, by one of the
        // coinbase's addresses or by its tag.
        pool_slugs
            .par_chunks_mut(4096)
            .zip(by_addr.par_chunks(4096))
            .enumerate()
            .for_each(|(chunk_idx, (out, addr_chunk))| {
                let base = min + chunk_idx * 4096;
                for (local, (slot, &addr_slug)) in out.iter_mut().zip(addr_chunk).enumerate() {
                    let coinbase_tag = coinbase_tags.get_at(base + local);
                    let tag_slug = pools
                        .find_from_coinbase_tag(coinbase_tag.as_bytes())
                        .map(|pool| pool.slug);
                    *slot = addr_slug
                        .into_iter()
                        .chain(tag_slug)
                        .min()
                        .unwrap_or(unknown);
                }
            });

        for &slug in &pool_slugs {
            self.block_pool.push(slug);
        }

        let _lock = exit.lock();
        self.block_pool.write()?;
        snapshot.update(min, self.block_pool.version(), &pool_slugs);
        Ok(())
    }

    /// Inverts the known pool payout addresses against the committed `h2i` and `a2t` stores,
    /// returning the smallest matching pool slug for each coinbase in `first_tx_indexes`.
    fn invert_by_addr(
        &self,
        indexer: &Indexer,
        committed: Lengths,
        first_tx_indexes: &[TxIndex],
    ) -> Result<Vec<Option<PoolSlug>>> {
        debug_assert!(!first_tx_indexes.is_empty());
        let stores = indexer.stores();
        #[cfg(debug_assertions)]
        let addr_readers = indexer.vecs().addrs.addr_readers();
        let known: Vec<_> = self.pools.addr_slugs().collect();
        let hits = known
            .par_iter()
            .map(|&(addr, slug)| -> Result<(PoolSlug, Vec<usize>)> {
                let output_type = OutputType::from(addr);
                let hash = AddrHash::from(addr);
                let Some(type_index) =
                    stores.addr_index(output_type, &hash, ReadMode::Blocking)?
                else {
                    return Ok((slug, Vec::new()));
                };
                if type_index >= committed.to_type_index(output_type) {
                    return Ok((slug, Vec::new()));
                }
                #[cfg(debug_assertions)]
                debug_assert_eq!(
                    addr_readers.get(output_type, type_index).as_ref(),
                    Some(addr),
                    "addr hash collision in h2i for {output_type:?} {type_index:?}",
                );
                let mut offsets = Vec::new();
                let mut cursor = 0usize;
                #[cfg(debug_assertions)]
                let mut prev_tx: Option<TxIndex> = None;
                for tx_index in stores.addr_tx_indexes_before(
                    output_type,
                    type_index,
                    committed.tx_index,
                )? {
                    let tx_index = tx_index?;
                    #[cfg(debug_assertions)]
                    {
                        debug_assert!(
                            prev_tx.is_none_or(|prev| tx_index > prev),
                            "a2t postings must be strictly ascending"
                        );
                        prev_tx = Some(tx_index);
                    }
                    match tx_index.cmp(&first_tx_indexes[cursor]) {
                        Ordering::Less => {}
                        Ordering::Equal => {
                            offsets.push(cursor);
                            cursor += 1;
                        }
                        Ordering::Greater => {
                            match first_tx_indexes[cursor + 1..].binary_search(&tx_index) {
                                Ok(rel) => {
                                    let offset = cursor + 1 + rel;
                                    offsets.push(offset);
                                    cursor = offset + 1;
                                }
                                Err(rel) => {
                                    cursor += 1 + rel;
                                }
                            }
                        }
                    }
                    if cursor >= first_tx_indexes.len() {
                        break;
                    }
                }
                Ok((slug, offsets))
            })
            .collect::<Result<Vec<_>>>()?;

        let mut by_addr: Vec<Option<PoolSlug>> = vec![None; first_tx_indexes.len()];
        for (slug, offsets) in hits {
            for offset in offsets {
                let slot = &mut by_addr[offset];
                *slot = Some(slot.map_or(slug, |prev| prev.min(slug)));
            }
        }
        Ok(by_addr)
    }

    /// Resolves address-based pool slugs block-by-block from each coinbase's outputs: used past
    /// the committed store bound (live tip updates, reorgs, and deferred-store runs).
    fn scan_by_addr(
        &self,
        indexer: &Indexer,
        first_tx_indexes: &[TxIndex],
    ) -> Result<Vec<Option<PoolSlug>>> {
        let pools = self.pools;
        let mut by_addr: Vec<Option<PoolSlug>> = vec![None; first_tx_indexes.len()];
        by_addr
            .par_chunks_mut(4096)
            .zip(first_tx_indexes.par_chunks(4096))
            .try_for_each(|(out_chunk, tx_chunk)| -> Result<()> {
                for (slot, &coinbase) in out_chunk.iter_mut().zip(tx_chunk) {
                    let tx = indexer.read_tx(coinbase)?;
                    *slot = tx
                        .output
                        .iter()
                        .filter_map(|txout| {
                            AddressBytes::try_from(&txout.script_pubkey)
                                .ok()
                                .and_then(|addr| pools.find_from_addr(&addr))
                                .map(|pool| pool.slug)
                        })
                        .min();
                }
                Ok(())
            })?;
        Ok(by_addr)
    }
}
