use bitview_compute::ComputeRollingStats;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::LookbackVecs;
use bitview_primitives::{HashPrice, HashValue, Hashrate, PartsPerMillionSigned32, Work};
use bitview_vecs::PerBlockCumulativeRolling;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Dollars, Height, ONE_DAY_IN_SEC_F64, Sats, Version};
use vecdb::{ComputeVec, DeltaSub, LazyDeltaVec, ReadableCloneableVec, ReadableVec};

use super::Vecs;

const ONE_PETA_HASH: f64 = 1_000_000_000_000_000.0;

/// Daily reward per PH/s. Every block proves positive work, so the hash rate is positive.
#[inline]
fn reward_per_phs(reward_24h: f64, hash_rate: f64) -> f64 {
    reward_24h / (hash_rate / ONE_PETA_HASH)
}

impl Vecs {
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        lookback: &LookbackVecs,
        work: &PerBlockCumulativeRolling<Work>,
        coinbase_sats_24h_sum: &impl ReadableVec<Height, Sats>,
        coinbase_usd_24h_sum: &impl ReadableVec<Height, Dollars>,
        exit: &Exit,
    ) -> Result<()> {
        let starting_height = indexer.compute_start().height;

        self.hashrate.value.height.compute_transform(
            starting_height,
            &work.sum._24h.height,
            |(_, work, ..)| Hashrate::from(f64::from(work) / ONE_DAY_IN_SEC_F64),
            exit,
        )?;

        let sma = &mut self.hashrate.sma;
        for (sma, days) in [
            (&mut sma._1w.height, 7),
            (&mut sma._1m.height, 30),
            (&mut sma._2m.height, 60),
            (&mut sma._1y.height, 365),
        ] {
            let starts = lookback.start_vec(days);
            let window_work = LazyDeltaVec::<Height, Work, Work, DeltaSub>::new(
                "block_work_window_sum",
                Version::ZERO,
                work.cumulative_source().read_only_boxed_clone(),
                starts.read_only_boxed_clone(),
            );
            let seconds = days as f64 * ONE_DAY_IN_SEC_F64;
            sma.compute_transform2(
                starting_height,
                &window_work,
                starts,
                // A window that still holds genesis is longer than the chain is old.
                |(_, work, start, ..)| {
                    Hashrate::from(if start == Height::ZERO {
                        f64::NAN
                    } else {
                        f64::from(work) / seconds
                    })
                },
                exit,
            )?;
        }

        // On the 7-day average, not the 24-hour estimate: see `RateVecs::ath`.
        let sma_1w = &self.hashrate.sma._1w.height;
        self.hashrate.ath.height.compute_all_time_high(starting_height, sma_1w, exit)?;

        self.hashrate.drawdown.fixed.height.compute_transform2(
            starting_height,
            sma_1w,
            &self.hashrate.ath.height,
            |(_, current, ath, ..)| {
                let ath = f64::from(ath);
                PartsPerMillionSigned32::from((f64::from(current) - ath) / ath)
            },
            exit,
        )?;

        // The 24-hour rate, unlike the high: it shares the coinbase sums' window, so luck cancels
        // into reward per unit of difficulty. NaN until that window is priced (no false low).
        self.hash_price.value.height.compute_transform2(
            starting_height,
            coinbase_usd_24h_sum,
            &self.hashrate.value.height,
            |(_, coinbase_sum, hashrate, ..)| {
                HashPrice::from(reward_per_phs(f64::from(coinbase_sum), f64::from(hashrate)))
            },
            exit,
        )?;

        self.hash_value.value.height.compute_transform2(
            starting_height,
            coinbase_sats_24h_sum,
            &self.hashrate.value.height,
            |(_, coinbase_sum, hashrate, ..)| {
                HashValue::from(reward_per_phs(f64::from(coinbase_sum), f64::from(hashrate)))
            },
            exit,
        )?;

        self.hash_price
            .compute_floor_and_rebound(starting_height, exit)?;
        self.hash_value.compute_floor_and_rebound(starting_height, exit)
    }
}
