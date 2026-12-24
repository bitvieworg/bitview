use std::{cmp::Reverse, ops::Range};

use bitview_api::{OldCoins, OldCoinsOrigin, OldestCoins};
use bitview_cohort::AgeRangeId;
use bitview_primitives::{BlockHash, CentsSats, Date, Dollars, Height, Index, Sats, Timestamp, TxOutIndex};
use bitview_vecs::price_of;
use rustc_hash::FxHashMap;
use vecdb::{ReadableVec, VecIndex};

use super::UtxoSetPoint;
use crate::{Error, OptionData, Query, Result, TipPin, read_range, read_sorted};

const LONGEST: usize = 100;

/// The ages old coins can be asked at, youngest first: those the age ranges start at.
pub fn old_coins_ages() -> impl Iterator<Item = &'static str> {
    AgeRangeId::ALL.iter().map(|range| range.start_name())
}

/// The blocks old coins are asked of.
pub struct ResolvedOldCoins {
    point: UtxoSetPoint,
    /// Seconds each coin had been still, at least.
    still: u32,
}

impl ResolvedOldCoins {
    /// The last block the answer covers.
    pub fn last(&self) -> Height {
        self.point.last
    }

    pub fn hash(&self) -> &BlockHash {
        self.point.hash()
    }

    /// Whether the day is over and below the reorg window: nothing changes it.
    pub fn is_settled(&self) -> bool {
        self.point.is_settled()
    }
}

/// The coins that came in with one block and moved in the blocks asked.
#[derive(Clone, Copy)]
struct Moved {
    origin: usize,
    value: Sats,
    coins: u64,
    /// At the price of the block each moved in.
    worth: Option<CentsSats>,
}

impl Query {
    /// The coins still for `age` that moved on `date`, or in the past 24 hours.
    pub fn resolve_old_coins(&self, age: &str, date: Option<Date>) -> Result<ResolvedOldCoins> {
        let range = (AgeRangeId::ALL.iter().find(|range| range.start_name() == age)).ok_or_else(|| {
            let ages = old_coins_ages().collect::<Vec<_>>().join(", ");
            Error::InvalidParam(format!("Unknown age `{age}`. Try: {ages}"))
        })?;
        Ok(ResolvedOldCoins {
            point: match date {
                None => self.utxo_set_point_past_day()?,
                Some(date) => self.utxo_set_point_date(date)?,
            },
            still: u32::try_from(range.bounds().start * 3_600).expect("an age in seconds"),
        })
    }

    /// Read from the blocks' journals, which hold their spends by the block the coins came from.
    pub fn old_coins(&self, asked: &ResolvedOldCoins) -> Result<OldCoins> {
        let point = &asked.point;
        let _reads = self.read_pin(point.pin.clone());
        let blocks = usize::from(point.first)..usize::from(point.last) + 1;
        let too_young = self.too_young(&blocks, asked.still)?;
        let prices = read_range(&self.plugins().price.spot.cents.height, blocks.clone())?;

        let mut by_origin = FxHashMap::<u32, Moved>::default();
        point.each_diff(|height, diff| {
            self.check_deadline()?;
            let at = height - blocks.start;
            let price = price_of(prices[at]);
            for (origin, amount) in diff.spent().take_while(|&(origin, _)| (origin as usize) < too_young[at]) {
                let moved = by_origin.entry(origin).or_insert(Moved {
                    origin: origin as usize,
                    value: Sats::ZERO,
                    coins: 0,
                    worth: Some(CentsSats::ZERO),
                });
                let value = Sats::new(amount.sats);
                moved.value += value;
                moved.coins += amount.count;
                moved.worth = (moved.worth.zip(price))
                    .map(|(worth, price)| worth + CentsSats::from_price_sats(price, value));
            }
            Ok(())
        })?;
        let mut lines: Vec<_> = by_origin.into_values().collect();
        lines.sort_unstable_by_key(|line| line.origin);

        let months = self.plugins().mappings.first_heights(Index::Month1);
        let month = |line: &Moved| months.partition_point(|&start| usize::from(start) <= line.origin);
        let largest: Vec<_> = (lines.chunk_by(|a, b| month(a) == month(b)))
            .filter_map(|lines| lines.iter().max_by_key(|line| (line.value, Reverse(line.origin))).copied())
            .collect();
        Ok(OldCoins {
            first: point.first,
            last: point.last,
            value: lines.iter().map(|line| line.value).sum(),
            coins: lines.iter().map(|line| line.coins).sum(),
            origins: lines.len(),
            longest: self.describe_moved(&lines[..lines.len().min(LONGEST)], &blocks, &too_young)?,
            largest_by_month: self.describe_moved(&largest, &blocks, &too_young)?,
        })
    }

    /// For each of `blocks`, the first block whose coins had not been `still` that long: the first
    /// past the latest time they could have moved at.
    fn too_young(&self, blocks: &Range<usize>, still: u32) -> Result<Vec<usize>> {
        let mappings = self.plugins().mappings;
        let monotonic = &mappings.timestamp.monotonic;
        let latest: Vec<_> = read_range(monotonic, blocks.clone())?
            .into_iter()
            .map(|time| time.checked_sub(still).map(Timestamp::new))
            .collect();
        // Each is among the blocks of its own UTC day, so only the times of those days are read.
        let day_start = |latest: Option<Timestamp>, after: usize| {
            let day = latest.and_then(|time| Index::Day1.timestamp_to_index(time));
            day.map_or(0, |day| {
                let start = mappings.first_height_at(Index::Day1, day + after);
                start.map_or(blocks.end, usize::from).min(blocks.end)
            })
        };
        let start = day_start(latest[0], 0);
        let times = read_range(monotonic, start..day_start(latest[latest.len() - 1], 1))?;
        Ok(latest
            .into_iter()
            .map(|latest| start + times.partition_point(|&time| Some(time) <= latest))
            .collect())
    }

    /// `lines`, in the order of their blocks.
    fn describe_moved(
        &self,
        lines: &[Moved],
        blocks: &Range<usize>,
        too_young: &[usize],
    ) -> Result<Vec<OldCoinsOrigin>> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let origins: Vec<_> = lines.iter().map(|line| line.origin).collect();
        let times = read_sorted(&vecs.blocks.timestamp, &origins)?;
        let prices = read_sorted(&plugins.price.spot.cents.height, &origins)?;
        // The coinbase's outputs are the block's first, up to those of its second transaction.
        let first_outputs = read_sorted(&vecs.outputs.first_txout_index, &origins)?;
        let seconds: Vec<_> = read_sorted(&vecs.transactions.first_tx_index, &origins)?
            .into_iter()
            .map(|coinbase| coinbase.to_usize() + 1)
            .collect();
        let mined: Vec<_> = (first_outputs.into_iter())
            .zip(read_sorted(&vecs.transactions.first_txout_index, &seconds)?)
            .map(|(first, end)| first.to_usize()..end.to_usize())
            .collect();
        let outputs: Vec<_> = mined.iter().cloned().flatten().collect();
        let mut outputs = read_sorted(plugins.outputs.spent.spending_txin_height(), &outputs)?
            .into_iter()
            .zip(read_sorted(&vecs.outputs.value, &outputs)?);
        Ok((lines.iter().zip(mined).zip(times.into_iter().zip(prices)))
            .map(|((line, mined), (time, price))| OldCoinsOrigin {
                last_moved_height: Height::from(line.origin),
                last_moved_time: time,
                value: line.value,
                coins: line.coins,
                mined: (outputs.by_ref().take(mined.len()))
                    .filter(|&(spent_at, _)| {
                        spent_at.map(usize::from).is_some_and(|at| {
                            blocks.contains(&at) && line.origin < too_young[at - blocks.start]
                        })
                    })
                    .map(|(_, value)| value)
                    .sum(),
                worth_then: price_of(price).map(|price| Dollars::from(line.value.value_at(price))),
                worth: line.worth.map(|worth| Dollars::from(worth.to_cents())),
            })
            .collect())
    }

    /// The oldest coin that moved on each day through the pinned tip's.
    pub fn oldest_coins(&self, TipPin { pin: _pin, height: tip }: &TipPin) -> Result<OldestCoins> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let end = usize::from(*tip) + 1;
        let oldest = read_range(plugins.inputs.oldest_spent(), 0..end)?;
        let mut starts: Vec<_> = plugins.mappings.day1.first_height.collect().into_iter().map(usize::from).collect();
        starts.truncate(starts.partition_point(|&start| start < end));
        starts.push(end);
        let days = starts.len() - 1;

        // Each day's oldest coin, the oldest of them first, as each column is read best.
        let mut coins: Vec<_> = (starts.windows(2).enumerate())
            .filter_map(|(day, blocks)| {
                let (output, height) = (blocks[0]..blocks[1]).map(|height| (oldest[height], height)).min()?;
                (output != TxOutIndex::COINBASE).then_some((output, height, day))
            })
            .collect();
        coins.sort_unstable();
        let heights = plugins.mappings.output_heights.load();
        let outputs: Vec<_> = coins.iter().map(|&(output, ..)| output.to_usize()).collect();
        let origins = (coins.iter())
            .map(|&(output, ..)| Ok(heights.get(output).data()?.to_usize()))
            .collect::<Result<Vec<_>>>()?;
        let seconds: Vec<_> = read_sorted(&vecs.transactions.first_tx_index, &origins)?
            .into_iter()
            .map(|coinbase| coinbase.to_usize() + 1)
            .collect();
        let mined_ends = read_sorted(&vecs.transactions.first_txout_index, &seconds)?;
        let times = read_sorted(&vecs.blocks.timestamp, &origins)?;
        let values = read_sorted(&vecs.outputs.value, &outputs)?;

        let mut answer = OldestCoins {
            height: vec![None; days],
            last_moved_height: vec![None; days],
            last_moved_time: vec![None; days],
            value: vec![None; days],
            mined: vec![None; days],
        };
        for (i, (output, height, day)) in coins.into_iter().enumerate() {
            answer.height[day] = Some(Height::from(height));
            answer.last_moved_height[day] = Some(Height::from(origins[i]));
            answer.last_moved_time[day] = Some(times[i]);
            answer.value[day] = Some(values[i]);
            answer.mined[day] = Some(if output < mined_ends[i] { values[i] } else { Sats::ZERO });
        }
        Ok(answer)
    }
}
