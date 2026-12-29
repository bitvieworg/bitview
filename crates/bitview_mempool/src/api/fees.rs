use bitview_error::{Error, Result};
use bitview_api::{FeeEstimates, PreciseRecommendedFees, RateNow};
use bitview_primitives::{FeeRate, Timestamp};

use super::progress::{NEAR, crowd, minutes};
use crate::{JsonBody, PendingView, ReadOnlyState, json, snapshot::{BlockStats, Snapshot}};

/// The size of the payment [`ReadOnlyState::rates_now`] is worked out for (vB): it spends one coin and
/// makes two.
const SIZE: f64 = 140.0;

impl ReadOnlyState {
    /// The projection, for an answer that says what to pay now: `StateUpdating` before the first one, and once the
    /// node has given no pool for five minutes ([`Self::followed`]), as rates of then say nothing of now.
    fn projection_now(&self) -> Result<&Snapshot> {
        let snapshot = self.snapshot();
        snapshot.ensure_projection()?;
        if !self.followed() {
            return Err(Error::updating());
        }
        Ok(snapshot)
    }

    /// mempool.space's whole-sat/vB recommendations (`/api/v1/fees/recommended`), as JSON.
    pub fn fees_json(&self) -> Result<JsonBody> {
        Ok(self.projection_now()?.fees_json())
    }

    /// mempool.space's precise recommendations (`/api/v1/fees/precise`).
    pub fn precise_fees(&self) -> Result<PreciseRecommendedFees> {
        Ok(self.projection_now()?.fees.precise.clone())
    }

    /// [`Self::precise_fees`] as JSON.
    pub fn precise_fees_json(&self) -> Result<JsonBody> {
        Ok(self.projection_now()?.precise_fees_json())
    }

    /// [`Self::precise_fees`] by Esplora's confirmation targets (`/api/fee-estimates`), as JSON.
    pub fn fee_estimates_json(&self) -> Result<JsonBody> {
        Ok(json::body(&FeeEstimates::from(&self.precise_fees()?)))
    }

    /// What a payment made now would get at each fee rate: [`Self::outlook`]'s place and time, but
    /// behind all who pay the same, not half of them. `lows` as there. `StateUpdating` when `view`
    /// settles anything (a newer block took part of the line), and once the node has given no pool for
    /// five minutes ([`Self::followed`]).
    pub fn rates_now(
        &self,
        view: &PendingView,
        lows: &[(Timestamp, FeeRate)],
    ) -> Result<Vec<RateNow>> {
        let pool = self.pool()?.at(view.tip())?;
        if !view.settles_nothing() || !self.followed() {
            return Err(Error::updating());
        }
        let mut rates = pool.graph.rates();
        let near = rates.partition_point(|row| row.block < NEAR);
        if self.timed(pool) && let Some(cheapest) = rates[..near].last() {
            // What each row puts ahead that the one above it doesn't.
            let mut added = vec![(0.0, 0.0); near];
            for (rate, waits, came) in crowd(pool, cheapest.rate, lows) {
                let row = &mut added[rates.partition_point(|row| row.rate > rate)];
                row.0 += waits;
                row.1 += came;
            }
            let (mut ahead, mut arrived) = (SIZE, 0.0);
            for (row, (waits, came)) in rates.iter_mut().zip(added) {
                ahead += waits;
                arrived += came;
                row.minutes = minutes(ahead, arrived);
                // A cheaper rate is never told a time where a dearer one has none.
                if row.minutes.is_none() {
                    break;
                }
            }
        }
        Ok(rates)
    }

    /// The rate in the middle of the next block's room, never under the least the node takes, and
    /// that least.
    pub fn next_middle(&self) -> Result<(FeeRate, FeeRate)> {
        let graph = &self.pool()?.graph;
        Ok((graph.next_middle, graph.min_fee))
    }

    /// [`Self::next_middle`]'s first at each past minute ([`Middles`]).
    ///
    /// [`Middles`]: crate::stores::Middles
    pub fn middles(&self) -> Result<impl Iterator<Item = (Timestamp, FeeRate)>> {
        Ok(self.pool()?.middles.iter())
    }

    pub fn block_stats(&self) -> Result<Vec<BlockStats>> {
        Ok(self.projection_now()?.block_stats.clone())
    }

    /// Every projected block's stats (`/api/v1/fees/mempool-blocks`), as JSON.
    pub fn mempool_blocks_json(&self) -> Result<JsonBody> {
        Ok(self.projection_now()?.blocks_json())
    }
}
