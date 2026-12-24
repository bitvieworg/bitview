use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use bitview_distribution::walk::{Reader, Sources};

use bitview_cohort::SpendableTypeId;
use bitview_plugin::{BootstrapAction, ComputePlugin, ComputePluginSet, PluginId, UpdateContext};
use bitview_plugin_addresses::{Dependencies as AddressesDependencies, Vecs as Addresses};
use bitview_plugin_age::{AgeConsumer, ID as AGE_ID, Vecs as Age};
use bitview_plugin_bedrock::{
    Dependencies as BedrockDependencies, ID as BEDROCK_ID,
    WalkDependencies as BedrockWalkDependencies,
};
use bitview_plugin_blocks::Dependencies as BlocksDependencies;
use bitview_plugin_blocks_v1::Dependencies as BlocksV1Dependencies;
use bitview_plugin_coinflow::{
    Dependencies as CoinflowDependencies, ID as COINFLOW_ID, Vecs as Coinflow,
};
use bitview_plugin_cointime::{Dependencies as CointimeDependencies, ID as COINTIME_ID};
use bitview_plugin_entry::Dependencies as EntryDependencies;
use bitview_plugin_exposed::Dependencies as ExposedDependencies;
use bitview_plugin_holders::{Dependencies as HoldersDependencies, Vecs as Holders};
use bitview_plugin_inputs::{
    Dependencies as InputsDependencies, ID as INPUTS_ID, Spends, Vecs as Inputs,
};
use bitview_plugin_mappings::Dependencies as MappingsDependencies;
use bitview_plugin_market::Dependencies as MarketDependencies;
use bitview_plugin_mining::{Dependencies as MiningDependencies, Vecs as Mining};
use bitview_plugin_op_return::Dependencies as OpReturnDependencies;
use bitview_plugin_outputs::{
    Creations, Dependencies as OutputsDependencies, ID as OUTPUTS_ID, Vecs as Outputs,
};
use bitview_plugin_patoshi::Dependencies as PatoshiDependencies;
use bitview_plugin_pools::Dependencies as PoolsDependencies;
use bitview_plugin_price::Dependencies as PriceDependencies;
use bitview_plugin_profitability::{ID as PROFITABILITY_ID, ProfitabilityConsumer};
use bitview_plugin_rarity_meter::Dependencies as RarityMeterDependencies;
use bitview_plugin_silent_payments::Dependencies as SilentPaymentsDependencies;
use bitview_plugin_supply::Dependencies as SupplyDependencies;
use bitview_plugin_transactions::{Dependencies as TransactionsDependencies, Vecs as Transactions};
use bitview_plugin_utxo_set::{Dependencies as UtxoSetDependencies, UrpdConsumer, UrpdHistory};
use bitview_plugin_utxos::{Dependencies as UtxosDependencies, Vecs as Utxos};
use bitview_traversable::Traversable;
use bitview_vecs::CachedSeries;
use bitview_error::Result;
use bitview_primitives::{Sats, Timestamp, Transaction};
use rayon::Scope;
use tracing::info;
use vecdb::{AnyVec, ReadableCloneableVec};

use crate::{
    DefaultPlugins,
    dispatch::{Failed, Meet, Root, fork_branch, spawn_root, spread},
    serial,
    timing::{Timed, finish_phased, log_compute, timed_compute, timed_phase, timed_phase_mut},
};

/// The URPD history's compute, timed apart from the UTXO set plugin that holds it.
const URPD: PluginId = PluginId::new("urpd");
/// The walk's own compute: what it spends outside its consumers, reading the sources, moving the
/// origins and finding the age crossings.
const WALK: PluginId = PluginId::new("walk");
/// The shared URPD history walk across Coinflow, Cointime and Bedrock.
const URPD_WALK: PluginId = PluginId::new("urpd_walk");

/// What the history's chain of plugins leaves to the tail.
struct HistoryChain<'t> {
    unspendable_value: &'t CachedSeries<Sats>,
    history: Arc<Reader<'t>>,
    /// Each block's monotonic time, the walk's.
    timestamps: &'t [Timestamp],
    urpd: &'t UrpdHistory,
    age: &'t Age,
    holders: &'t Holders,
    coinflow: &'t mut Coinflow,
    /// How long Coinflow's first part took.
    coinflow_primary: Duration,
}

impl DefaultPlugins {
    /// Computes the indexer and returns whether its index moved. A reader that failed at the next
    /// height leaves it where it was (and logged why); every dependent ends each update at the
    /// indexer's tip (an update that errs stops the process, and bootstrap computes every plugin),
    /// so then there is nothing to compute, publish or log.
    fn index(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        let indexer_step = serial::step(bitview_plugin_indexer::ID);
        let next = self.indexer.vecs().next_height();
        let start = Instant::now();
        self.indexer.compute((), context)?;
        #[cfg(feature = "bench-cpu")]
        {
            if serial::enabled() {
                self.indexer.wait_for_background()?;
            }
        }
        indexer_step.end();
        let moved = self.indexer.vecs().next_height() != next;
        if moved {
            log_compute(bitview_plugin_indexer::ID, start.elapsed());
        }
        Ok(moved)
    }

    /// A reorg rolls the address state (rewritten in place) back before the indexer rolls back,
    /// each lowering the publication first: address readers never wait for earlier pins to
    /// drain, they find the state at another length than their pin and answer that it is
    /// updating. A rollback that cannot land (`roll_back_to` returns 0) leaves the state for the
    /// address plugin's compute to reset (lowering the publication to genesis first). Bootstrap
    /// has no readers; its plugins roll back as they compute. Returns whether it rolled back.
    fn roll_back_reorg(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        let Some(starting) = self.indexer.reorg()? else {
            return Ok(false);
        };
        let _lock = context.exit().lock();
        self.addresses
            .roll_back_to(usize::from(starting.height), &self.indexer)?;
        self.indexer.roll_back_to(&starting)?;
        Ok(true)
    }

    /// Starts each plugin once every plugin its `Dependencies` borrow has computed, keeping each
    /// plugin's internal order, inside rayon's pool. The long branches each run whole on the first
    /// worker to come free, out of reach of other workers' waits: Inputs, Outputs, Transactions
    /// (after Blocks, then Mining, OP_RETURN and Pools), Addresses, UTXOs and Silent payments.
    /// Market runs on the caller, which then takes branches too.
    /// The second of Inputs' spends and Outputs' creations to complete runs the UTXO set, the walk
    /// of its history (the URPD history, Age and Profitability), then Holders, forks Entry (a pure
    /// leaf) off onto an OS thread, and runs Coinflow's primary pass while Inputs and Outputs
    /// finish their remaining series (and Patoshi) in parallel. The second of that chain and
    /// Mining's to complete runs Supply, Cointime's primary pass, one shared `UrpdWalk` across
    /// Coinflow, Cointime and Bedrock, then forks Bedrock's single-threaded entry-supply pass
    /// beside Rarity meter. The second of Addresses and UTXOs to complete computes Exposed. Both
    /// scopes end once every plugin has; then the extended block rows copy from them.
    fn compute_dependents(&mut self, context: UpdateContext<'_>) -> Result<()> {
        bitview_alloc::collect();
        let failed = Failed::default();
        // Entered once, so every join here and every parallel call in a plugin starts on a pool
        // worker: a push to its own queue that idle workers steal. Called from a thread outside
        // the pool, each would be injected, and workers take injected jobs only when nothing is
        // left to steal: minutes under a full pool.
        let joined = thread::scope(|threads| {
            rayon::scope(|scope| self.compute_in_pool(scope, threads, &failed, context))
        });
        joined?;
        failed.into_inner().unwrap().map_or(Ok(()), Err)?;
        // Copies what the plugins above computed, so it runs once they all have.
        timed_compute(
            &mut *self.blocks_v1,
            BlocksV1Dependencies {
                indexer: &self.indexer,
                inputs: &self.inputs,
                outputs: &self.outputs,
                mining: &self.mining,
                transactions: &self.transactions,
                pools: &self.pools,
                price: &self.price,
                utxo_set: &self.utxo_set,
            },
            context,
        )
    }

    fn compute_in_pool<'t, 'e, 'r>(
        &'t mut self,
        scope: &Scope<'r>,
        threads: &'t thread::Scope<'t, 'e>,
        failed: &'t Failed,
        context: UpdateContext<'t>,
    ) -> Result<()>
    where
        't: 'r,
    {
        let indexer = self.indexer.as_ref();
        let from = indexer.compute_start().height;

        timed_compute(
            &mut *self.mappings,
            MappingsDependencies { indexer },
            context,
        )?;
        let mappings = self.mappings.as_ref();
        timed_compute(
            &mut *self.price,
            PriceDependencies { indexer, mappings },
            context,
        )?;
        let price = self.price.as_ref();

        let (supply, cointime, bedrock, rarity_meter, urpd_walk) = (
            &mut *self.supply,
            &mut *self.cointime,
            &mut *self.bedrock,
            &mut *self.rarity_meter,
            &mut self.urpd_walk,
        );
        let tail = Arc::new(Meet::new(
            move |(mining, transactions): (&'t Mining, &'t Transactions),
                  HistoryChain {
                      unspendable_value,
                      history,
                      timestamps,
                      urpd,
                      age,
                      holders,
                      coinflow,
                      coinflow_primary,
                  }: HistoryChain<'t>|
                  -> Result<()> {
                timed_compute(
                    &mut *supply,
                    SupplyDependencies {
                        indexer,
                        unspendable_value,
                        mining,
                        price,
                    },
                    context,
                )?;
                let cointime_deps = CointimeDependencies {
                    urpd,
                    indexer,
                    mappings,
                    price,
                    inflation_rate: &supply.inflation_rate,
                    volume_1y: &transactions.transfer_volume.sum._1y,
                    subsidy_cents: &mining.rewards.subsidy.cumulative.cents.height,
                    age,
                    holders,
                };
                let (cointime_primary, ()) = timed_phase(COINTIME_ID, || {
                    cointime.compute_primary(cointime_deps, context)
                })?;

                // Bedrock prepares first while Coinflow and Cointime are still immutable; it
                // clones their weight readers so all three walk the URPD history in one pass.
                let (bedrock_prep, bedrock_walk) =
                    timed_phase_mut(BEDROCK_ID, &mut *bedrock, |bedrock| {
                        bedrock.walk_consumer(
                            BedrockWalkDependencies {
                                urpd,
                                price,
                                indexer,
                                mappings,
                                age,
                                holders,
                                cointime,
                                coinflow,
                            },
                            context,
                        )
                    })?;
                let bedrock_start = bedrock_walk.range().start;
                let (coinflow_prep, coinflow_walk) =
                    timed_phase_mut(COINFLOW_ID, &mut *coinflow, |coinflow| {
                        coinflow.cost_basis_consumer(
                            CoinflowDependencies {
                                urpd,
                                indexer,
                                mappings,
                                price,
                                age,
                            },
                            context.exit(),
                        )
                    })?;
                let (cointime_prep, cointime_walk) =
                    timed_phase_mut(COINTIME_ID, &mut *cointime, |cointime| {
                        cointime.cost_basis_consumer(cointime_deps, context.exit())
                    })?;

                context.announce("Cointime", cointime_walk.range());
                let walk_step = serial::step(URPD_WALK);
                let walk_start = Instant::now();
                urpd_walk.run(urpd, &mut [coinflow_walk, cointime_walk, bedrock_walk])?;
                walk_step.end();
                log_compute(URPD_WALK, walk_start.elapsed());

                let (coinflow, cointime): (&'t _, &'t _) = (coinflow, cointime);
                finish_phased(coinflow, coinflow_primary + coinflow_prep, context)?;
                finish_phased(cointime, cointime_primary + cointime_prep, context)?;

                // Bedrock's entry-supply pass is single-threaded and independent of Rarity meter:
                // fork it onto an OS thread while Rarity meter's parallel work runs on this worker.
                fork_branch(threads, failed, "bedrock-entry", move || {
                    let (entry_elapsed, ()) = timed_phase(BEDROCK_ID, || {
                        bedrock.compute_entry_supply(
                            bedrock_start,
                            BedrockDependencies {
                                urpd,
                                history: &history,
                                timestamps,
                                price,
                                indexer,
                                mappings,
                                age,
                                holders,
                                cointime,
                                coinflow,
                            },
                            context,
                        )
                    })?;
                    finish_phased(&*bedrock, bedrock_prep + entry_elapsed, context)
                })?;
                timed_compute(
                    &mut *rarity_meter,
                    RarityMeterDependencies {
                        indexer,
                        price,
                        holders,
                        cointime,
                        coinflow,
                    },
                    context,
                )
            },
        ));

        let (utxo_set, age, profitability, holders, coinflow, entry) = (
            &mut *self.utxo_set,
            &mut *self.age,
            &mut *self.profitability,
            &mut *self.holders,
            &mut *self.coinflow,
            &mut *self.entry,
        );
        let history_tail = tail.clone();
        let history_chain = Arc::new(Meet::new(
            move |spends: &'t Spends,
                  (creations, unspendable_value): (&'t Creations, &'t CachedSeries<Sats>)|
                  -> Result<()> {
                timed_compute(
                    &mut *utxo_set,
                    UtxoSetDependencies {
                        spends,
                        creations,
                        from,
                        end: creations.end(),
                    },
                    context,
                )?;

                // One walk of the history computes everything that follows the coins block by
                // block.
                let walk_step = serial::step(WALK);
                let (history, walk, urpd) = { utxo_set }.walk(spends, creations)?;
                let history = Arc::new(history);
                let timestamps = mappings.timestamp.monotonic.read_only_boxed_clone();
                let sources = Sources {
                    history: &history,
                    prices: price.by_height(),
                    price_version: price.spot.cents.height.version(),
                    timestamps: &timestamps,
                };
                let mut cells = Timed::new(URPD, || {
                    UrpdConsumer::new(urpd, sources, from, context)
                })?;
                let mut age_walk = Timed::new(AGE_ID, || age.consumer(sources, from, context))?;
                let mut profitability_walk = Timed::new(PROFITABILITY_ID, || {
                    profitability.consumer(sources, from, context)
                })?;
                let start = Instant::now();
                walk.run(sources, &mut [&mut cells, &mut age_walk, &mut profitability_walk])?;
                walk_step.end();
                log_compute(
                    WALK,
                    start.elapsed().saturating_sub(
                        cells.walked() + age_walk.walked() + profitability_walk.walked(),
                    ),
                );
                cells.finish(drop);
                age_walk.finish(AgeConsumer::keep);
                profitability_walk.finish(ProfitabilityConsumer::keep);
                serial::compact(AGE_ID, Some(age.database()), context)?;
                serial::compact(PROFITABILITY_ID, Some(profitability.database()), context)?;
                let (walk, urpd, age): (&'t _, &'t _, &'t _) = (walk, urpd, age);

                timed_compute(
                    &mut *holders,
                    HoldersDependencies { from, age, price },
                    context,
                )?;
                let holders: &'t _ = holders;

                // Entry is a single-threaded leaf depending only on Holders and the walk: fork it
                // onto an OS thread before Coinflow's parallel primary pass runs on this worker.
                let capitalized_price = holders
                    .cohorts
                    .all
                    .cost_basis
                    .by_dollar
                    .avg
                    .cents
                    .height
                    .read_only_boxed_clone();
                let entry_history = Arc::clone(&history);
                fork_branch(threads, failed, "entry", move || {
                    let sources = Sources {
                        history: &entry_history,
                        prices: price.by_height(),
                        price_version: price.spot.cents.height.version(),
                        timestamps: &timestamps,
                    };
                    timed_compute(
                        &mut *entry,
                        EntryDependencies {
                            sources,
                            walk,
                            from,
                            capitalized_price: &capitalized_price,
                        },
                        context,
                    )
                })?;

                let (coinflow_primary, ()) = timed_phase(COINFLOW_ID, || {
                    coinflow.compute_primary(
                        CoinflowDependencies {
                            urpd,
                            indexer,
                            mappings,
                            price,
                            age,
                        },
                        context,
                    )
                })?;
                history_tail.right(HistoryChain {
                    unspendable_value,
                    history,
                    timestamps: walk.timestamps(),
                    urpd,
                    age,
                    holders,
                    coinflow,
                    coinflow_primary,
                })
            },
        ));

        let (blocks, transactions, mining, op_return, pools) = (
            &mut *self.blocks,
            &mut *self.transactions,
            &mut *self.mining,
            &mut *self.op_return,
            &mut *self.pools,
        );
        // Blocks, then Transactions, in place: pushed beside Transactions, Blocks could be taken
        // by Market's waits. From zero it adds 4 s to this chain's 830, which ends long before
        // Addresses; at the tip the tail waits for the history side instead (Mining ended after
        // Holders in 1 of 40 single heavy regtest blocks), and Blocks as a root of its own meeting
        // Transactions at Mining measured no faster.
        let mining_chain: Root<'r> = Box::new(move |_| {
            timed_compute(&mut *blocks, BlocksDependencies { indexer, mappings }, context)?;
            timed_compute(
                &mut *transactions,
                TransactionsDependencies {
                    indexer,
                    mappings,
                    price,
                },
                context,
            )?;
            let (blocks, transactions): (&_, &_) = (blocks, transactions);
            timed_compute(
                &mut *mining,
                MiningDependencies {
                    indexer,
                    mappings,
                    blocks,
                    transactions,
                    price,
                },
                context,
            )?;
            let mining: &_ = mining;
            tail.left((mining, transactions))?;
            // Nothing waits for these: in place, where no wait can take them.
            timed_compute(
                op_return,
                OpReturnDependencies {
                    indexer,
                    fees: &transactions.fees,
                    price,
                },
                context,
            )?;
            timed_compute(
                pools,
                PoolsDependencies {
                    indexer,
                    blocks,
                    transactions,
                    mining,
                    mappings,
                },
                context,
            )
        });

        let (inputs, outputs, patoshi) =
            (&mut *self.inputs, &mut *self.outputs, &mut *self.patoshi);
        let inputs_history = history_chain.clone();
        let inputs: Root<'r> = Box::new(move |scope| {
            let deps = InputsDependencies { mappings, indexer };
            let (first, (spends, tail)) =
                timed_phase(INPUTS_ID, || Inputs::compute_spends(inputs, deps, context))?;
            let run_tail = move || -> Result<()> {
                let db = tail.database();
                let (rest, ()) = timed_phase(INPUTS_ID, || tail.compute(deps, context))?;
                log_compute(INPUTS_ID, first + rest);
                serial::compact(INPUTS_ID, Some(db), context)
            };
            if let Some((spends, outputs, run)) = inputs_history.take_left(spends) {
                // Run the critical-path history chain in place and offload the shorter tail.
                spawn_root(scope, failed, context, Box::new(move |_| run_tail()));
                run(spends, outputs)
            } else {
                run_tail()
            }
        });
        let outputs: Root<'r> = Box::new(move |scope| {
            let deps = OutputsDependencies {
                indexer,
                mappings,
                price,
            };
            let (first, (creations, unspendable_value, tail)) = timed_phase(OUTPUTS_ID, || {
                Outputs::compute_creations(outputs, deps, context)
            })?;
            let run_tail = move || -> Result<()> {
                let db = tail.database();
                let (rest, spend_heights) =
                    timed_phase(OUTPUTS_ID, || tail.compute(deps, context))?;
                log_compute(OUTPUTS_ID, first + rest);
                serial::compact(OUTPUTS_ID, Some(db), context)?;
                // Patoshi reads the spends Outputs just staged (served from the read-only clone's
                // overlay until written after publish).
                timed_compute(
                    patoshi,
                    PatoshiDependencies {
                        indexer,
                        spend_heights,
                        prices: &price.spot.cents.height,
                    },
                    context,
                )
            };
            if let Some((spends, outputs, run)) =
                history_chain.take_right((creations, unspendable_value))
            {
                // Run the critical-path history chain in place and offload the shorter tail.
                spawn_root(scope, failed, context, Box::new(move |_| run_tail()));
                run(spends, outputs)
            } else {
                run_tail()
            }
        });
        let (addresses, utxos, silent_payments, exposed) = (
            &mut *self.addresses,
            &mut *self.utxos,
            &mut *self.silent_payments,
            &mut *self.exposed,
        );
        // Exposed sums the exposed addresses' supply (Addresses) and bare multisig's (UTXOs), two
        // roots that run apart: whichever finishes second computes it, in place.
        let exposed_meet = Arc::new(Meet::new(
            move |addresses: &'t Addresses, utxos: &'t Utxos| {
                timed_compute(
                    exposed,
                    ExposedDependencies {
                        exposed_address_supply: addresses.exposed_address_supply(),
                        p2ms_supply: utxos.type_supply(SpendableTypeId::P2MS),
                        from,
                    },
                    context,
                )
            },
        ));
        let addresses_meet = exposed_meet.clone();
        let addresses: Root<'r> = Box::new(move |_| {
            timed_compute(
                &mut *addresses,
                AddressesDependencies {
                    indexer,
                    mappings,
                    price,
                },
                context,
            )?;
            addresses_meet.left(addresses)
        });
        let utxos: Root<'r> = Box::new(move |_| {
            timed_compute(
                &mut *utxos,
                UtxosDependencies {
                    indexer,
                    mappings,
                    price,
                },
                context,
            )?;
            exposed_meet.right(utxos)
        });
        // Silent payments read only the indexer and Core's block files.
        let silent_payments: Root<'r> = Box::new(move |_| {
            timed_compute(
                silent_payments,
                SilentPaymentsDependencies { indexer },
                context,
            )
        });
        // Longest path first, so a pool with fewer workers than roots leaves the shorter ones waiting.
        let market = &mut *self.market;
        spread(
            scope,
            failed,
            context,
            vec![addresses, mining_chain, utxos, outputs, inputs, silent_payments],
            || {
                timed_compute(
                    market,
                    MarketDependencies {
                        indexer,
                        price,
                        mappings,
                    },
                    context,
                )
            },
        );
        Ok(())
    }
}

impl ComputePluginSet for DefaultPlugins {
    fn bootstrap_compute(&mut self, context: UpdateContext<'_>) -> Result<BootstrapAction> {
        // (A stop can have left plugins behind the indexer.)
        if self.indexer.resume_as_is(context)? {
            self.compute_dependents(context)?;
            return Ok(BootstrapAction::Ready);
        }
        let blocks_behind = if cfg!(debug_assertions) {
            0
        } else {
            let chain_height = self.indexer.reader().client().get_last_height()?;
            // Local progress: the published height can sit at a rollback floor.
            chain_height.saturating_sub(*self.indexer.vecs().next_height())
        };
        let far_behind = blocks_behind > bitview_plugin_indexer::CATCH_UP_BLOCKS;
        if far_behind {
            info!("Indexing {blocks_behind} blocks before initializing metrics");
        }

        // A pass that moved nothing would reimport the same plugins into the same failure: the
        // steady-state loop retries it every second.
        if self.index(context)? && far_behind {
            // The compaction it scheduled goes with the reload, and the computing after it needs the room.
            let _lock = context.exit().lock();
            self.indexer.vecs().db().compact()?;
            return Ok(BootstrapAction::Reimport);
        }
        self.compute_dependents(context)?;

        Ok(BootstrapAction::Ready)
    }

    fn compute(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        let rolled_back = self.roll_back_reorg(context)?;
        if !self.index(context)? && !rolled_back {
            return Ok(false);
        }
        self.compute_dependents(context)?;
        Ok(true)
    }

    fn commit(&mut self, complete: bool) -> Result<()> {
        let lengths = {
            let _step = serial::step(bitview_plugin_indexer::ID);
            self.indexer.prepare_commit()?
        };
        // Each series' open periods, as every plugin computed them: published with the lengths.
        let open_periods = self.open_periods.snapshot();
        // Address state changes in place: it is published with the lengths, under the lock its
        // readers take before they pin, so they read the state of the publication they pin.
        let _step = serial::step(bitview_plugin_addresses::ID);
        self.addresses.publish_state_with(|| {
            let _step = serial::step(bitview_plugin_indexer::ID);
            self.indexer.publish(lengths, complete, open_periods)
        })
    }

    fn write_published(&mut self) -> Result<()> {
        self.utxo_set.publish_state();
        let (addresses, outputs) = serial::join(
            || {
                let _step = serial::step(bitview_plugin_addresses::ID);
                self.addresses.write_published_state()
            },
            || {
                let _step = serial::step(bitview_plugin_outputs::ID);
                self.outputs.write_published_state()
            },
        );
        addresses?;
        outputs?;
        // What the update's writes held back until it was published (a midnight's rows).
        let start = Instant::now();
        let mut wrote = false;
        for vec in self.iter_any_stored_mut() {
            wrote |= vec.write_held()?;
        }
        if wrote {
            info!("Wrote held rows in {:.2?}", start.elapsed());
        }
        Ok(())
    }

    // The reads an update spends most of its time on when idle minutes left them on disk: the
    // indexer's lookups and the addresses' data. Not the spend index: its writes read their pages
    // from disk either way (rawdb's indexed writes on macOS).
    fn warm(&self, txs: &[Arc<Transaction>]) {
        self.addresses.warm(&self.indexer.warm(txs));
    }
}
