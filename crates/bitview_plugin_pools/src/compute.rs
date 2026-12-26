use bitview_compute::{prepare_computed, write_chunks, write_locked};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_plugin_blocks::Vecs as BlocksVecs;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mining::Vecs as MiningVecs;
use bitview_plugin_transactions::Vecs as TransactionsVecs;
use bitview_primitives::{AddrHash, Count, PoolSlug};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{AddressBytes, CoinbaseTag, Height, OutputType, TxIndex};
use rustc_hash::FxHashMap;
use rayon::prelude::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use vecdb::{
    AnyStoredVec, AnyVec, ReadMode, ReadableVec, TypedVec, VecIndex, Version, WritableVec,
};

use crate::{
    Dependencies, Vecs,
    pool_heights::{Column, Running, TOTALS},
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

        let changed = self.compute_pool(indexer, exit)?;
        self.fill_heights(changed, blocks, transactions, mining, exit)?;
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
        self.stratum_v2_tagged.compute_from(
            from,
            &indexer.vecs().blocks.coinbase_tag,
            |_, tag| Count::from(tagged_stratum_v2(&tag)),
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
trait ChainTotal: AnyVec {
    /// Each block's value from `start` to `end`.
    fn block_values_into(&self, start: usize, end: usize, out: &mut Vec<u64>);
}

impl<V> ChainTotal for V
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
    /// Adds the blocks from `changed` on, and each one's value of every [`Column`], to their pools.
    fn fill_heights(
        &mut self,
        changed: usize,
        blocks: &BlocksVecs,
        transactions: &TransactionsVecs,
        mining: &MiningVecs,
        exit: &Exit,
    ) -> Result<()> {
        let (coinbase, fees) = (
            &mining.rewards.coinbase.cumulative,
            &mining.rewards.fees.cumulative,
        );
        let locktime = &blocks.coinbase_locktime;
        // Dynamic dispatch is once per source per chunk, not per block.
        let source = |column| -> &dyn ChainTotal {
            match column {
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
        let version = Column::ALL
            .iter()
            .map(|&column| source(column).version())
            .fold(self.block_pool.version(), |sum, version| sum + version);
        // A shorter source re-fills from its end, so no stale total survives.
        let to = Column::ALL
            .iter()
            .fold(self.block_pool.len(), |to, &column| to.min(source(column).len()));
        let start = to.min(changed);
        let mut snapshot = self.heights.stage();
        if snapshot.cut(version, start) {
            self.heights.publish(snapshot.clone());
        }
        let from = prepare_computed([&mut self.totals], version, start, exit)?;
        // A run's first update names every block again; the totals go on from their stored rows.
        self.block_pool
            .for_each_range_at(snapshot.len(), to, |slug| snapshot.push(slug));

        let mut running = FxHashMap::<PoolSlug, Running>::default();
        let mut slugs = Vec::new();
        let mut columns: [Vec<u64>; TOTALS] = Default::default();
        // Bounded chunks: long refills keep little scratch.
        for chunk in write_chunks(from..to) {
            let (start, end) = (chunk.start, chunk.end);
            self.block_pool
                .collect_range_into_at(start, end, &mut slugs);
            for column in Column::ALL {
                source(column).block_values_into(start, end, &mut columns[column as usize]);
            }
            for (i, &slug) in slugs.iter().enumerate() {
                let running = running.entry(slug).or_insert_with(|| {
                    snapshot
                        .last_before(slug, from)
                        .map(|height| {
                            self.totals
                                .collect_one(height)
                                .expect("every block before the first new one has its totals")
                        })
                        .unwrap_or_default()
                });
                running.add(std::array::from_fn(|column| columns[column][i]));
                self.totals.push(*running);
            }
            write_locked([&mut self.totals], exit)?;
        }
        self.heights.publish(snapshot);
        Ok(())
    }

    /// Names each new block's pool, and returns the first height it named.
    fn compute_pool(&mut self, indexer: &Indexer, exit: &Exit) -> Result<usize> {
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

        // From block 0 (a first sync, a changed pool list) the addresses' histories answer for the
        // whole chain in 0.6 s, its coinbases in 16. From any later block, only the new blocks'
        // coinbases are read, whatever the number of blocks.
        let mut by_addr = if min == 0 {
            self.invert_by_addr(indexer, &first_tx_indexes)?
        } else {
            Vec::new()
        };
        let inverted = by_addr.len();
        by_addr.extend(self.scan_by_addr(indexer, &first_tx_indexes[inverted..])?);

        let pools = self.pools;
        let coinbase_tags = indexer.vecs().blocks.coinbase_tag.reader();
        // mempool.space's order: the first pool in the list that matches, by one of the
        // coinbase's addresses or by its tag.
        let slugs: Vec<_> = by_addr
            .par_iter()
            .enumerate()
            .with_min_len(4096)
            .map(|(offset, &by_addr)| {
                let by_tag = pools
                    .find_from_coinbase_tag(coinbase_tags.get_at(min + offset).as_bytes())
                    .map(|pool| pool.slug);
                by_addr.into_iter().chain(by_tag).min().unwrap_or(unknown)
            })
            .collect();

        for slug in slugs {
            self.block_pool.push(slug);
        }

        let _lock = exit.lock();
        self.block_pool.write()?;
        Ok(min)
    }

    /// Inverts the known pool payout addresses against the committed `h2i` and `a2t` stores,
    /// returning the smallest matching pool slug for each coinbase in `first_tx_indexes`, which
    /// start at block 0, up to the blocks the stores hold.
    fn invert_by_addr(
        &self,
        indexer: &Indexer,
        first_tx_indexes: &[TxIndex],
    ) -> Result<Vec<Option<PoolSlug>>> {
        let committed = indexer.stores_lengths()?;
        let held = committed.height.to_usize().min(first_tx_indexes.len());
        let first_tx_indexes = &first_tx_indexes[..held];
        let Some(last) = held.checked_sub(1) else {
            return Ok(Vec::new());
        };
        let stores = indexer.stores();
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
                let blocks = stores
                    .addr_tx_indexes(output_type, type_index, TxIndex::ZERO..committed.tx_index)?
                    .filter_map(|tx_index| {
                        tx_index
                            .map(|tx_index| first_tx_indexes.binary_search(&tx_index).ok())
                            .transpose()
                    })
                    .collect::<Result<_>>()?;
                Ok((slug, blocks))
            })
            .collect::<Result<Vec<_>>>()?;

        let mut by_addr: Vec<Option<PoolSlug>> = vec![None; first_tx_indexes.len()];
        for (slug, blocks) in hits {
            for block in blocks {
                let slot = &mut by_addr[block];
                *slot = Some(slot.map_or(slug, |prev| prev.min(slug)));
            }
        }
        debug_assert_eq!(
            by_addr[last..],
            self.scan_by_addr(indexer, &first_tx_indexes[last..])?,
            "inverted pool lookup diverged at height {last}",
        );
        Ok(by_addr)
    }

    /// The smallest pool slug among the known addresses each coinbase pays, read from its outputs.
    fn scan_by_addr(
        &self,
        indexer: &Indexer,
        first_tx_indexes: &[TxIndex],
    ) -> Result<Vec<Option<PoolSlug>>> {
        let pools = self.pools;
        first_tx_indexes
            .par_iter()
            .map(|&coinbase| -> Result<Option<PoolSlug>> {
                let tx = indexer.read_tx(coinbase)?;
                Ok(tx
                    .output
                    .iter()
                    .filter_map(|txout| {
                        AddressBytes::try_from(&txout.script_pubkey)
                            .ok()
                            .and_then(|addr| pools.find_from_addr(&addr))
                            .map(|pool| pool.slug)
                    })
                    .min())
            })
            .collect()
    }
}
