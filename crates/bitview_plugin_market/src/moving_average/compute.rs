use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_primitives::{Cents, Day1};
use bitview_vecs::priced_from;
use bitview_error::Result;
use bitview_exit::Exit;
use vecdb::{AnyVec, ComputeVec, ReadableVec, VecIndex};

use super::Vecs;

impl Vecs {
    /// Averages of daily closes, each day's close being the price at its last block; at a block,
    /// its own price stands in for its day's close. Every calendar day counts: one without a
    /// block carries the previous close, as the `day1` close does.
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        prices: &PriceVecs,
        exit: &Exit,
    ) -> Result<()> {
        let from = indexer.compute_start().height;
        let spot = &prices.spot.cents.height;
        let day1 = &mappings.height.day1;
        let priced = priced_from();

        // The closes of the days before the newest block's, from the first priced day's on: a
        // block reads only days before its own. Reread each update (about 6,000 day closes, each
        // the stored price at its day's last block), so no state carries between updates and a
        // restart or a reorg needs no retained window.
        let len = spot.len().min(day1.len());
        let first_day = (priced.to_usize() < len)
            .then(|| day1.collect_one(priced))
            .flatten();
        let closes: Vec<f64> = first_day.map_or_else(Vec::new, |first| {
            let last = day1.collect_one_at(len - 1).unwrap();
            prices
                .spot
                .cents
                .day1
                .collect_range_at(first.to_usize(), last.to_usize())
                .into_iter()
                .map(|close| f64::from(close.unwrap()))
                .collect()
        });
        // Days since the first priced day: none before it, or on a chain without prices.
        let offset = |day: Day1| day.to_usize().checked_sub(first_day?.to_usize());

        let mut sums = Vec::with_capacity(closes.len() + 1);
        sums.push(0.0);
        for close in &closes {
            sums.push(sums.last().unwrap() + close);
        }
        for (days, sma) in self.sma.periods.iter_mut() {
            // Null until the window's first day is the first priced day or later.
            sma.cents.compute_transform2(
                from,
                spot,
                day1,
                |(_, spot, day, ..)| match offset(day) {
                    Some(k) if k + 1 >= days => {
                        Cents::from((sums[k] - sums[k + 1 - days] + f64::from(spot)) / days as f64)
                    }
                    _ => Cents::NAN,
                },
                exit,
            )?;
            sma.price.compute_ratio(from, spot, exit)?;
        }

        let mut ends = Vec::with_capacity(closes.len());
        for (days, ema) in self.ema.iter_mut() {
            let alpha = 2.0 / (days as f64 + 1.0);
            // Each day's average at its close, seeded by the first priced day's close.
            ends.clear();
            for &close in &closes {
                ends.push(ends.last().map_or(close, |&end| alpha * close + (1.0 - alpha) * end));
            }
            ema.cents.compute_transform2(
                from,
                spot,
                day1,
                |(height, spot, day, ..)| match offset(day) {
                    Some(0) if height >= priced => spot,
                    Some(k) if k > 0 => {
                        Cents::from(alpha * f64::from(spot) + (1.0 - alpha) * ends[k - 1])
                    }
                    _ => Cents::NAN,
                },
                exit,
            )?;
            ema.price.compute_ratio(from, spot, exit)?;
        }

        Ok(())
    }
}
