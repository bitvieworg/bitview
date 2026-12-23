use std::{cmp::Reverse, ops::Range};

use bitview_api::{OldCoins, OldCoinsPayment, OldestCoins};
use bitview_cohort::AgeRangeId;
use bitview_primitives::{BlockHash, Cents, Date, Day1, Dollars, Height, Index, Sats, TxIndex, TxOutIndex};
use bitview_vecs::price_of;
use vecdb::{ReadableVec, VecIndex};

use crate::{
    Error, OptionData, Query, Result, TipPin,
    pin::{ReadPin, block_span},
    read_range, read_sorted,
};

/// The blocks an answer covers when the request names no day: a day of them.
const RECENT: usize = 144;
const LONGEST: usize = 100;

/// The ages old coins can be asked at, youngest first: those the age ranges start at.
pub fn old_coins_ages() -> impl Iterator<Item = &'static str> {
    AgeRangeId::ALL.iter().map(|range| range.start_name())
}

/// The blocks old coins are asked of, under the pin the answer reads under.
pub struct ResolvedOldCoins {
    pin: ReadPin,
    /// Seconds each coin had been still, at least.
    still: u32,
    blocks: Range<usize>,
    hash: BlockHash,
    settled: bool,
}

impl ResolvedOldCoins {
    /// The last block the answer covers.
    pub fn last(&self) -> Height {
        Height::from(self.blocks.end - 1)
    }

    pub fn hash(&self) -> BlockHash {
        self.hash
    }

    /// Whether the day is over and below the reorg window: nothing changes it.
    pub fn is_settled(&self) -> bool {
        self.settled
    }
}

/// The coins a payment spent among those asked for.
#[derive(Clone)]
struct Payment {
    height: usize,
    tx: TxIndex,
    /// From its first such input to its last.
    inputs: Range<usize>,
    /// Those coins are the ones created before this output.
    young: TxOutIndex,
    value: Sats,
    coins: usize,
    oldest: TxOutIndex,
}

impl Query {
    /// The payments of a UTC day, or of the latest blocks, that spent coins still for `age`.
    pub fn resolve_old_coins(&self, age: &str, date: Option<Date>) -> Result<ResolvedOldCoins> {
        let range = (AgeRangeId::ALL.iter().find(|range| range.start_name() == age)).ok_or_else(|| {
            let ages = old_coins_ages().collect::<Vec<_>>().join(", ");
            Error::InvalidParam(format!("Unknown age `{age}`. Try: {ages}"))
        })?;
        let TipPin { pin, height: tip } = self.pin_tip()?;
        let end = usize::from(tip) + 1;
        let (blocks, settled) = match date {
            None => (end.saturating_sub(RECENT)..end, false),
            Some(date) => self.day_heights(Day1::try_from(date)?, end, &pin)?,
        };
        let last = Height::from(blocks.end - 1);
        Ok(ResolvedOldCoins {
            still: u32::try_from(range.bounds().start * 3_600).expect("an age in seconds"),
            hash: self.indexer().vecs().blocks.blockhash.collect_one(last).data()?,
            blocks,
            settled,
            pin,
        })
    }

    /// Read a block at a time: of a day's payments, half a million on a busy one, only those the
    /// answer lists are kept.
    pub fn old_coins(&self, asked: &ResolvedOldCoins) -> Result<OldCoins> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let blocks = asked.blocks.clone();
        let times = read_range(&plugins.mappings.timestamp.monotonic, 0..blocks.end)?;
        let oldest = read_range(plugins.inputs.oldest_spent(), blocks.clone())?;
        let mut months = plugins.mappings.first_heights(Index::Month1);
        months.truncate(months.partition_point(|&start| start <= asked.last()));
        let months: Vec<_> = months.into_iter().map(usize::from).collect();
        let first_outputs = read_sorted(&vecs.outputs.first_txout_index, &months)?;

        let (mut value, mut coins, mut count) = (Sats::ZERO, 0, 0);
        let mut longest: Vec<Payment> = Vec::new();
        let mut largest: Vec<Option<Payment>> = vec![None; months.len()];
        for (height, oldest) in blocks.zip(oldest) {
            self.check_deadline()?;
            // The first output too young: the first of the first block past the latest time.
            let young = if asked.still == 0 {
                TxOutIndex::COINBASE
            } else {
                let Some(latest) = times[height].checked_sub(asked.still) else { continue };
                let first = times[..height].partition_point(|&time| *time <= latest);
                vecs.outputs.first_txout_index.collect_one_at(first).data()?
            };
            if oldest >= young {
                continue;
            }
            let payments = self.old_payments(height, young, &asked.pin)?;
            count += payments.len();
            for payment in &payments {
                value += payment.value;
                coins += payment.coins;
                // The month its oldest coin last moved in.
                let month = first_outputs.partition_point(|&first| first <= payment.oldest) - 1;
                let size = |payment: &Payment| (payment.value, Reverse(payment.oldest));
                if largest[month].as_ref().is_none_or(|largest| size(payment) > size(largest)) {
                    largest[month] = Some(payment.clone());
                }
            }
            longest.extend(payments);
            longest.sort_unstable_by_key(|payment| payment.oldest);
            longest.truncate(LONGEST);
        }
        let describe = |payment: &Payment| self.describe_old_payment(payment);
        Ok(OldCoins {
            first: Height::from(asked.blocks.start),
            last: asked.last(),
            value,
            coins,
            payments: count,
            longest: longest.iter().map(describe).collect::<Result<_>>()?,
            largest_by_month: largest.iter().flatten().map(describe).collect::<Result<_>>()?,
        })
    }

    /// The payments of a block that spent outputs created before `young`, in order.
    fn old_payments(&self, height: usize, young: TxOutIndex, pin: &ReadPin) -> Result<Vec<Payment>> {
        let (vecs, lengths) = (self.indexer().vecs(), pin.lengths());
        let inputs = block_span(
            &vecs.inputs.first_txin_index,
            Height::from(height),
            lengths,
            lengths.txin_index.to_usize(),
        )?;
        // (A coinbase input's marker is past every output.)
        let (rows, outputs): (Vec<_>, Vec<_>) = (inputs.start..)
            .zip(read_range(&*vecs.inputs.txout_index, inputs)?)
            .filter(|&(_, output)| output < young)
            .unzip();
        let txs = read_sorted(&vecs.inputs.tx_index, &rows)?;
        let values = read_sorted(&vecs.inputs.row, &rows)?;
        let mut payments: Vec<Payment> = Vec::new();
        for (((input, output), tx), row) in rows.into_iter().zip(outputs).zip(txs).zip(values) {
            match payments.last_mut() {
                Some(payment) if payment.tx == tx => {
                    payment.inputs.end = input + 1;
                    payment.value += row.value;
                    payment.coins += 1;
                    payment.oldest = payment.oldest.min(output);
                }
                _ => payments.push(Payment {
                    height,
                    tx,
                    inputs: input..input + 1,
                    young,
                    value: row.value,
                    coins: 1,
                    oldest: output,
                }),
            }
        }
        Ok(payments)
    }

    fn describe_old_payment(&self, payment: &Payment) -> Result<OldCoinsPayment> {
        let (vecs, plugins) = (self.indexer().vecs(), self.plugins());
        let heights = plugins.mappings.output_heights.load();
        let mut prices = plugins.price.spot.cents.height.cursor();
        let mut price = |height: usize| -> Result<Option<Cents>> { Ok(price_of(prices.get(height).data()?)) };

        let inputs = payment.inputs.clone();
        let mut coins: Vec<_> = read_range(&*vecs.inputs.txout_index, inputs.clone())?
            .into_iter()
            .zip(read_range(&vecs.inputs.row, inputs)?)
            .filter(|&(output, _)| output < payment.young)
            .map(|(output, row)| (output, row.value))
            .collect();
        coins.sort_unstable();
        let (mut mined, mut worth_then) = (Sats::ZERO, Some(Cents::ZERO));
        for coins in coins.chunk_by(|&(a, _), &(b, _)| heights.get(a) == heights.get(b)) {
            let origin = heights.get(coins[0].0).data()?;
            let coinbase = vecs.transactions.first_tx_index.collect_one(origin).data()?;
            let mined_end = vecs.transactions.first_txout_index.collect_one(coinbase.incremented()).data()?;
            let sum = |coins: &[(TxOutIndex, Sats)]| coins.iter().map(|&(_, value)| value).sum::<Sats>();
            mined += sum(&coins[..coins.partition_point(|&(output, _)| output < mined_end)]);
            let price = price(usize::from(origin))?;
            worth_then = worth_then.zip(price).map(|(worth, price)| worth + sum(coins).value_at(price));
        }
        let time = |height| vecs.blocks.timestamp.collect_one(height).data();
        let (height, last_moved_height) = (Height::from(payment.height), heights.get(payment.oldest).data()?);
        Ok(OldCoinsPayment {
            height,
            time: time(height)?,
            value: payment.value,
            coins: payment.coins,
            mined,
            last_moved_height,
            last_moved_time: time(last_moved_height)?,
            worth_then: worth_then.map(Dollars::from),
            worth: price(payment.height)?.map(|price| Dollars::from(payment.value.value_at(price))),
        })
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
