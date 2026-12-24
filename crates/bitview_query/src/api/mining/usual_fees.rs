use std::array;

use bitview_api::UsualFees;
use bitview_primitives::{Date, Day1, FeeRate};
use vecdb::{ReadableVec, VecIndex};

use crate::{Error, OptionData, Query, Result, TipPin};

/// Eight weeks: every hour counted on 56 days, every day of the week eight times.
const DAYS: usize = 56;

impl Query {
    /// When blocks have usually been cheaper to get into, over the [`DAYS`] whole UTC days before
    /// the tip's. Measured on the fortnights since 2017, each against the 8 weeks before it: the
    /// order of the hours holds, and Sunday stays under the weekdays (93% of them). The other days
    /// are one figure because no order among them holds, not even Saturday's (85%, 68% in 2026). A
    /// block nobody paid in says nothing of a price.
    pub fn usual_fees(&self, at: &TipPin) -> Result<UsualFees> {
        let plugins = self.plugins();
        let mappings = &plugins.mappings;
        let today = mappings.height.day1.collect_one(at.height).data()?.to_usize();
        let first_day = today.saturating_sub(DAYS);
        let first_block = |day| mappings.day1.first_height.collect_one_at(day).data();
        let start = first_block(first_day)?.to_usize();
        let end = first_block(today)?.to_usize();

        let low = &plugins.transactions.fees.effective_fee_rate.distribution.min;
        let rates = low.collect_range_at(start, end);
        // Counted from Thursday 1 January 2009, 00:00 UTC.
        let hours = mappings.height.hour1.collect_range_at(start, end);
        if rates.len() != end - start || hours.len() != end - start {
            return Err(Error::Internal("Incomplete usual fees window"));
        }

        let mut by_hour: [Vec<FeeRate>; 24] = array::from_fn(|_| Vec::new());
        let [mut sunday, mut other_days] = [const { Vec::new() }; 2];
        for (rate, hour) in rates.into_iter().zip(hours) {
            if rate.or_zero() == FeeRate::ZERO {
                continue;
            }
            let hour = hour.to_usize();
            by_hour[hour % 24].push(rate);
            let day = if hour / 24 % 7 == 3 { &mut sunday } else { &mut other_days };
            day.push(rate);
        }

        Ok(UsualFees {
            first_day: Date::from(Day1::from(first_day)),
            last_day: Date::from(Day1::from(today.saturating_sub(1))),
            hours: by_hour.map(median),
            sunday: median(sunday),
            other_days: median(other_days),
        })
    }
}

/// The middle rate, the higher of the two when they are even: always one a block had.
fn median(mut rates: Vec<FeeRate>) -> Option<FeeRate> {
    rates.sort_unstable();
    rates.get(rates.len() / 2).copied()
}
