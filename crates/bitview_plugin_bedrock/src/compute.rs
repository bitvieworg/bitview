use std::{
    mem,
    ops::Range,
    time::{Duration, Instant},
};

use bitview_cohort::AgeRange;
use bitview_compute::{
    Inputs, WRITE_INTERVAL, day_closes, prepare_computed, prepare_days, resolve_cohort_weight,
    write_locked,
};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::{BoundedRatio, Day1, Percent, Ratio};
use bitview_urpd::{
    COMPUTE_VERSION as URPD_COMPUTE_VERSION, UrpdCells, UrpdConsumer, UrpdTiles, UrpdWalkConsumer,
};
use bitview_error::{OptionData, Result};
use bitview_exit::Exit;
use bitview_primitives::{Cents, Height, Sats, Version};
use log::info;
use vecdb::{AnyStoredVec, AnyVec, Cursor, ReadableBoxedVec, ReadableVec, VecIndex};

use crate::{
    BlockResult, CALIBRATION_VERSION, Calibration, Calibrations, CumulativeBucket, DayRank,
    Dependencies, LossShares, Measures, ModeVecs, Modes, Vecs, WalkDependencies,
};

/// Transient inputs held on [`Vecs`] while a shared URPD walk runs so Bedrock releases its borrows
/// of `cointime` and `coinflow` before their own consumers start; cleared before `EntrySupply`.
pub(crate) struct WalkCache {
    cointime: AgeRange<ReadableBoxedVec<Height, BoundedRatio>>,
    coinflow: AgeRange<ReadableBoxedVec<Height, BoundedRatio>>,
    calibrations: Vec<Calibrations>,
}

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        dependencies: Self::Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        let mut walk = mem::take(&mut self.walk);
        let result = self
            .walk_consumer(dependencies.walk(), context)
            .and_then(|consumer| {
                let start = consumer.range().start;
                walk.run(dependencies.urpd, &mut [consumer]).map(|()| start)
            });
        self.walk = walk;
        let start = result?;
        self.compute_entry_supply(start, dependencies, context)
    }
}

impl Vecs {
    /// Calibrates the loss-share thresholds and readies Bedrock's [`UrpdWalkConsumer`] for a shared
    /// [`bitview_urpd::UrpdWalk`]. Does not retain borrows of `cointime` or `coinflow`, so their
    /// own walk consumers can run alongside it in the same walk. Checking
    /// `Plugin::storage().available()` is the composer's job when calling phases directly instead
    /// of [`ComputePlugin::compute`].
    pub fn walk_consumer<'a>(
        &'a mut self,
        dependencies: WalkDependencies<'a, '_>,
        context: UpdateContext<'a>,
    ) -> Result<UrpdWalkConsumer<'a>> {
        let exit = context.exit();
        exit.check()?;
        self.db.sync_bg_tasks()?;
        let WalkDependencies {
            urpd,
            price,
            indexer,
            mappings,
            age,
            holders,
            cointime,
            coinflow,
        } = dependencies;
        let prices = &price.spot.cents.height;
        let day_of_height = &mappings.height.day1;
        let first_height = &mappings.day1.first_height;
        let cointime_wakefulness = cointime.age_ranges.urpd_weight_readers();
        let age_supplies = age.age_supplies();
        let coinflow_mobility = coinflow.age_ranges.urpd_weight_readers();
        let all = &holders.cohorts.all;
        let loss_shares = LossShares {
            awake: Measures {
                supply: cointime.all_awake_supply_in_loss_share(),
                capital: cointime.all_awake_capital_in_loss_share(),
            },
            mobile: Measures {
                supply: coinflow.all_mobile_supply_in_loss_share(),
                capital: coinflow.all_mobile_capital_in_loss_share(),
            },
            unweighted: Measures {
                supply: &all.supply.in_loss.share.fixed.height,
                capital: &all.capital.in_loss.share.fixed.height,
            },
        };
        let mut inputs = Inputs::new(
            urpd.version() + URPD_COMPUTE_VERSION + CALIBRATION_VERSION,
            [prices as &dyn AnyVec, age.all_supply()]
                .into_iter()
                .chain(loss_shares.sources())
                .chain(age_supplies.iter().map(|vec| *vec as &dyn AnyVec))
                .chain(cointime_wakefulness.iter().map(|vec| vec as &dyn AnyVec))
                .chain(coinflow_mobility.iter().map(|vec| vec as &dyn AnyVec)),
        );
        inputs.len = inputs.len.min(urpd.len());
        let source_version = inputs.version;
        let rank_version = Version::ONE
            + source_version
            + day_of_height.version()
            + first_height.version();
        let ranked_days =
            prepare_computed(day_vecs(&mut self.modes), rank_version, usize::MAX, exit)?;
        let range = inputs.prepare(
            self.modes
                .iter_mut()
                .flat_map(ModeVecs::walk_stored_mut)
                .collect::<Vec<_>>(),
            usize::from(indexer.compute_start().height),
            exit,
        )?;
        let (start, end) = (range.start, range.end);
        context.announce("Bedrock", start..end);
        // The ranks resume on their own: with the walk, or before it where they are behind (new
        // or reset), observing those blocks without thresholds. They hold every closed day, and
        // the open day's blocks are observed: they're behind only before the day after them.
        let observed = first_height
            .collect_one(Day1::from(ranked_days + 1))
            .map_or(start, usize::from)
            .min(start);
        let days = self.prepare_days(day_of_height, observed, end, rank_version, exit)?;
        // A day's low needs every block of it observed in turn: the calibration kept from the
        // last update holds the open day's ranks so far, or it starts again at the day's first block.
        let mut calibration = match self.calibration.take() {
            Some(c) if c.end == observed && c.version == source_version && c.day == days.start => c,
            _ => {
                let day_start = first_height.collect_one_at(days.start).data()?;
                Calibration::from_sources(
                    &loss_shares,
                    day_start.into(),
                    days.start,
                    source_version,
                )
            }
        };
        // The calibrations follow the stored loss shares alone, so one sequential pass fixes them
        // and the URPD evaluation can walk in parallel.
        let mut closes = day_closes(first_height, days.clone(), end)
            .into_iter()
            .peekable();
        let mut day_ranks = Vec::with_capacity(days.len());
        let mut calibrations = Vec::with_capacity(end - start);
        let mut shares_at = loss_shares.reader(calibration.end, end);
        for index in calibration.end..end {
            while closes
                .next_if(|close| close.is_none_or(|close| close < index))
                .is_some()
            {
                day_ranks.push(calibration.close_day());
            }
            let shares = shares_at(index);
            if index >= start {
                calibrations.push(calibration.calibrate(&shares));
            }
            calibration.observe(shares);
        }
        if closes.next().is_some() {
            day_ranks.push(calibration.day_ranks());
        }
        debug_assert_eq!(closes.len(), 0, "the blocks end in the open day");
        self.write_ranks(days, &day_ranks, exit)?;
        drop(day_ranks);

        let Vecs {
            modes,
            calibration: cal_slot,
            walk_scratch,
            walk_cache,
            ..
        } = self;
        let cache = walk_cache.insert(WalkCache {
            cointime: cointime_wakefulness,
            coinflow: coinflow_mobility,
            calibrations,
        });
        let consumer = BedrockConsumer {
            range,
            modes,
            calibration: Some(calibration),
            kept_calibration: cal_slot,
            calibrations: &cache.calibrations,
            prices,
            supplies: age_supplies,
            cointime: &cache.cointime,
            coinflow: &cache.coinflow,
            last_progress: Instant::now(),
            exit,
        };
        Ok(UrpdWalkConsumer::new(consumer, walk_scratch))
    }

    /// Computes Bedrock's entry layers after its URPD walk has written depths and marks at spot,
    /// each age range under its mode's weight (`supplies`, `wakefulness`, `mobility`): their own
    /// group, so each resumes from where it was written.
    pub fn compute_entry_supply(
        &mut self,
        max_from: usize,
        dependencies: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        context.exit().check()?;
        self.walk_cache = None;
        let history = dependencies.history;
        let prices = &dependencies.price.spot.cents.height;
        let timestamps = &dependencies.mappings.timestamp.monotonic;
        let supplies = dependencies.age.age_supplies();
        let wakefulness = dependencies.cointime.age_ranges.urpd_weight_sources();
        let mobility = dependencies.coinflow.age_ranges.urpd_weight_sources();
        let inputs = Inputs::new(
            Version::ONE,
            self.modes
                .iter()
                .flat_map(|vecs| vecs.measures.iter())
                .flat_map(|vecs| {
                    [
                        &vecs.depth_stored as &dyn AnyVec,
                        &vecs.marks_at_spot_stored,
                    ]
                })
                .chain([prices as &dyn AnyVec, timestamps])
                .chain(supplies.iter().map(|vec| *vec as &dyn AnyVec))
                .chain(wakefulness.iter().map(|vec| *vec as &dyn AnyVec))
                .chain(mobility.iter().map(|vec| *vec as &dyn AnyVec)),
        );
        let range = inputs.prepare(
            self.modes
                .iter_mut()
                .flat_map(ModeVecs::entry_stored_mut)
                .collect::<Vec<_>>(),
            max_from,
            context.exit(),
        )?;
        let mut entry_supply = mem::take(&mut self.entry_supply);
        entry_supply.resume(&range, &self.modes, history, prices, timestamps)?;
        let (from, to) = (range.start, range.end);
        let mut supplies =
            AgeRange::from_fn(|age| (*age.select(&supplies)).bounded_cursor_at(from, to));
        let mut wakefulness =
            AgeRange::from_fn(|age| (*age.select(&wakefulness)).bounded_cursor_at(from, to));
        let mut mobility =
            AgeRange::from_fn(|age| (*age.select(&mobility)).bounded_cursor_at(from, to));
        let weights_at = |height: usize| {
            let held = AgeRange::from_fn(|age| {
                age.select_mut(&mut supplies)
                    .get(height)
                    .expect("validated age supply range")
            });
            Modes {
                awake: Some(weights(height, &mut wakefulness, &held)),
                mobile: Some(weights(height, &mut mobility, &held)),
                unweighted: None,
            }
        };
        entry_supply.compute(range, history, &mut self.modes, weights_at, context.exit())?;
        self.entry_supply = entry_supply;
        Ok(())
    }

    /// The days to write once the blocks from `changed` on may have changed, before block `end`:
    /// from the day of the block before `changed` through the open day.
    fn prepare_days(
        &mut self,
        day_of_height: &impl ReadableVec<Height, Day1>,
        changed: usize,
        end: usize,
        version: Version,
        exit: &Exit,
    ) -> Result<Range<usize>> {
        let days = end
            .checked_sub(1)
            .map(|last| day_of_height.collect_one_at(last).data())
            .transpose()?
            .map_or(0, |day| day.to_usize() + 1);
        let first_day = prepare_days(
            day_vecs(&mut self.modes),
            version,
            day_of_height,
            Height::from(changed),
            days,
            exit,
        )?;
        Ok(first_day..days)
    }

    /// Each of `days`' ranks, the last one open.
    fn write_ranks(
        &mut self,
        days: Range<usize>,
        ranks: &[Modes<Measures<DayRank>>],
        exit: &Exit,
    ) -> Result<()> {
        debug_assert_eq!(days.len(), ranks.len());
        let last_day = days.end.saturating_sub(1);
        for (day, ranks) in days.zip(ranks) {
            let open = day == last_day;
            for (vecs, rank) in self
                .modes
                .iter_mut()
                .flat_map(|vecs| vecs.measures.iter_mut())
                .zip(ranks.versions())
            {
                vecs.in_profit_share_rank
                    .push_period(Ratio::from(rank.close), open);
                vecs.in_profit_share_low
                    .push_period(Percent::from(rank.low * 100.0), open);
                vecs.in_profit_share_low_rank
                    .push_period(Ratio::from(rank.low_rank), open);
            }
        }
        write_locked(day_vecs(&mut self.modes), exit)
    }
}

/// Every version's day-level vecs, as one group of their two value types.
fn day_vecs(modes: &mut Modes<ModeVecs>) -> Vec<&mut dyn AnyStoredVec> {
    modes
        .iter_mut()
        .flat_map(|vecs| vecs.measures.iter_mut())
        .flat_map(|vecs| {
            [
                &mut vecs.in_profit_share_rank as &mut dyn AnyStoredVec,
                &mut vecs.in_profit_share_low,
                &mut vecs.in_profit_share_low_rank,
            ]
        })
        .collect()
}

/// A mode's weight of each age range at `height`, read the same way by every pass: 0 for a range
/// with none yet (rule 9b).
fn weights<V: ReadableVec<Height, BoundedRatio>>(
    height: usize,
    cursors: &mut AgeRange<Cursor<'_, Height, BoundedRatio, V>>,
    supplies: &AgeRange<Sats>,
) -> AgeRange<f64> {
    AgeRange::from_fn(|age| {
        let weight = age.select_mut(cursors).get(height);
        resolve_cohort_weight(weight, *age.select(supplies)).map_or(0.0, f64::from)
    })
}

struct BedrockConsumer<'a, P, S> {
    range: Range<usize>,
    modes: &'a mut Modes<ModeVecs>,
    /// The state after the last block, kept for the next update once the walk is done.
    calibration: Option<Calibration>,
    kept_calibration: &'a mut Option<Calibration>,
    /// Each block's.
    calibrations: &'a [Calibrations],
    prices: &'a P,
    supplies: AgeRange<&'a S>,
    cointime: &'a AgeRange<ReadableBoxedVec<Height, BoundedRatio>>,
    coinflow: &'a AgeRange<ReadableBoxedVec<Height, BoundedRatio>>,
    last_progress: Instant,
    exit: &'a Exit,
}

type WeightCursors<'w> =
    AgeRange<Cursor<'w, Height, BoundedRatio, ReadableBoxedVec<Height, BoundedRatio>>>;

struct Worker<'w, P: ReadableVec<Height, Cents>, S: ReadableVec<Height, Sats>> {
    prices: Cursor<'w, Height, Cents, P>,
    supplies: AgeRange<Cursor<'w, Height, Sats, S>>,
    cointime: WeightCursors<'w>,
    coinflow: WeightCursors<'w>,
}

impl<P, S> UrpdConsumer for BedrockConsumer<'_, P, S>
where
    P: ReadableVec<Height, Cents> + Sync,
    S: ReadableVec<Height, Sats> + Sync,
{
    const TILED: bool = false;
    type Scratch = Vec<CumulativeBucket>;
    type Worker<'w>
        = Worker<'w, P, S>
    where
        Self: 'w;
    type Output = BlockResult;

    fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    fn worker(&self, Range { start, end }: Range<usize>) -> Worker<'_, P, S> {
        Worker {
            prices: self.prices.bounded_cursor_at(start, end),
            supplies: AgeRange::from_fn(|age| {
                age.select(&self.supplies).bounded_cursor_at(start, end)
            }),
            cointime: AgeRange::from_fn(|age| {
                age.select(self.cointime).bounded_cursor_at(start, end)
            }),
            coinflow: AgeRange::from_fn(|age| {
                age.select(self.coinflow).bounded_cursor_at(start, end)
            }),
        }
    }

    fn compute(
        &self,
        worker: &mut Worker<'_, P, S>,
        scratch: &mut Self::Scratch,
        height: Height,
        cells: &UrpdCells,
        _: Option<&UrpdTiles>,
    ) -> BlockResult {
        let index = usize::from(height);
        let calibrations = &self.calibrations[index - self.range.start];
        let mut result = BlockResult::undefined();
        if calibrations
            .versions()
            .any(|calibrated| calibrated.thresholds.is_defined())
        {
            let spot = worker.prices.get(index).expect("validated price range");
            let supplies = AgeRange::from_fn(|age| {
                age.select_mut(&mut worker.supplies)
                    .get(index)
                    .expect("validated age supply range")
            });
            let wakefulness = weights(index, &mut worker.cointime, &supplies);
            let mobility = weights(index, &mut worker.coinflow, &supplies);
            result.evaluate(
                calibrations,
                spot,
                cells,
                &[Some(&wakefulness), Some(&mobility)],
                scratch,
            );
        }
        result
    }

    fn consume(&mut self, height: Height, result: BlockResult) -> Result<()> {
        let Range { start, end } = self.range;
        let calibrations = &self.calibrations[usize::from(height) - start];
        for ((vecs, result), calibrations) in
            self.modes.iter_mut().zip(result.iter()).zip(calibrations.iter())
        {
            vecs.push(result, calibrations);
        }
        let end_block = usize::from(height) + 1;
        if end_block.is_multiple_of(1_000)
            && self.last_progress.elapsed() >= Duration::from_secs(10)
        {
            info!(
                "Computing Bedrock: block {height}/{}, {}/{} blocks",
                end - 1,
                end_block - start,
                end - start
            );
            self.last_progress = Instant::now();
        }
        if end_block.is_multiple_of(WRITE_INTERVAL) || end_block == end {
            write_locked(self.modes.iter_mut().flat_map(ModeVecs::walk_stored_mut), self.exit)?;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        *self.kept_calibration = self.calibration.take();
        Ok(())
    }
}
