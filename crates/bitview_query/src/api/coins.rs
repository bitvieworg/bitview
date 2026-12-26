use bitview_api::Coins;
use bitview_primitives::{Bitcoin, Cents, Dollars, Sats};
use bitview_vecs::price_of;
use bytes::Bytes;
use vecdb::ReadableVec;

use super::UtxoSetPoint;
use crate::{Error, Formula, OptionData, Query, Result, read_range};

/// Blocks evaluated at once, so a rule's columns stay in the CPU's cache: a stored page of times,
/// two of prices.
const CHUNK: usize = 4096;
const DAY: f64 = 86_400.0;

/// What a rule reads of a coin. Every coin a block created shares them, so a rule is read once per
/// block.
#[derive(Clone, Copy)]
enum Field {
    Age,
    Block,
    Paid,
    Price,
}

const FIELDS: [(&str, Field, &str); 4] = [
    ("age", Field::Age, "days since the coin last moved"),
    ("paid", Field::Paid, "the dollar price of a bitcoin when it last moved"),
    ("price", Field::Price, "the dollar price at the block asked about"),
    ("block", Field::Block, "the height it last moved at"),
];

/// A formula over a coin's fields, true or false for each coin.
#[derive(Clone)]
pub struct CoinRule {
    text: String,
    formula: Formula,
    fields: Vec<Field>,
}

impl CoinRule {
    /// A call that works.
    const EXAMPLE: &str = "where=age >= 210 and paid > 2 * price&at=2022-06-18";

    /// Everything a rule can be refused for, so that a wrong one never waits for a block's set.
    pub fn parse(query: &Query, text: String) -> Result<Self> {
        let read = || {
            let formula = Formula::rule(&text)?;
            let fields = (formula.series().iter())
                .map(|name| {
                    let known = FIELDS.iter().find(|(known, ..)| *known == name.as_str());
                    known.map(|&(_, field, _)| field).ok_or_else(|| {
                        Error::InvalidParam(format!(
                            "A coin has no `{name}`: a rule reads {}. For a date, use its block; for every coin, `age >= 0`",
                            Self::fields()
                        ))
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            // Over no rows, by the evaluator itself: true or false for each coin, or refused.
            query.holds(&formula, vec![Vec::new(); fields.len()])?;
            Ok((formula, fields))
        };
        let (formula, fields) = read().map_err(|error: Error| error.with_example(Self::EXAMPLE))?;
        Ok(Self { text, formula, fields })
    }

    /// The fields and what they hold, as the route's description lists them.
    pub fn fields() -> String {
        FIELDS.map(|(name, _, meaning)| format!("`{name}` ({meaning})")).join(", ")
    }
}

impl UtxoSetPoint {
    /// The coins unspent after block `last` that `rule` holds for, added up, as the JSON of `Coins`.
    pub fn coins_json(&self, query: &Query, rule: CoinRule) -> Result<Bytes> {
        let state = self.state()?;
        let (sats, counts) = (state.sats(), state.counts());
        let plugins = query.plugins();
        let (prices, times) = (&plugins.price.spot.cents.height, &plugins.mappings.timestamp.monotonic);
        let now = usize::from(times.collect_one(self.last).data()?);
        let price = prices.collect_one(self.last).data()?;

        let (mut held, mut outputs, mut undecided) = (0, 0, 0);
        // In sats × cents.
        let mut cost = 0_u128;
        for from in (0..sats.len()).step_by(CHUNK) {
            let to = sats.len().min(from + CHUNK);
            let paid = read_range(prices, from..to)?;
            let columns = (rule.fields.iter())
                .map(|field| {
                    Ok(match field {
                        Field::Age => (read_range(times, from..to)?.into_iter())
                            .map(|moved| (now - usize::from(moved)) as f64 / DAY)
                            .collect(),
                        Field::Block => (from..to).map(|block| block as f64).collect(),
                        Field::Paid => paid.iter().map(|paid| *paid.to_dollars()).collect(),
                        Field::Price => vec![*price.to_dollars(); to - from],
                    })
                })
                .collect::<Result<_>>()?;
            let holds = query.holds(&rule.formula, columns)?;
            for (((holds, &sats), &count), paid) in
                holds.iter().zip(&sats[from..to]).zip(&counts[from..to]).zip(&paid)
            {
                if *holds == 1.0 {
                    held += sats;
                    outputs += u64::from(count);
                    cost += u128::from(sats) * u128::from(paid.finite_inner().unwrap_or(0));
                } else if holds.is_nan() {
                    undecided += sats;
                }
            }
        }

        // Zero to the rule before the first price; served as none, as on a chain without prices.
        let price = price_of(price).and_then(Cents::finite_inner);
        let usd = |sats_cents: i128| Dollars::from(sats_cents as f64 / (Sats::ONE_BTC_U64 * 100) as f64);
        let (cost, worth) = (cost as i128, price.map(|price| i128::from(held) * i128::from(price)));
        let share = |part: f64, whole: u64| (whole > 0).then(|| part / whole as f64);
        let coins = Coins {
            rule: rule.text,
            height: self.last,
            hash: self.hash,
            date: self.date,
            price: price.map(|price| Cents::new(price).to_dollars()),
            btc: Bitcoin::from(Sats::new(held)),
            share_of_all_bitcoin_pct: share(100.0 * held as f64, state.total().sats),
            average_paid: price.and(share(cost as f64 / 100.0, held)).map(Dollars::from),
            cost_usd: worth.map(|_| usd(cost)),
            worth_usd: worth.map(usd),
            profit_usd: worth.map(|worth| usd(worth - cost)),
            outputs,
            undecided_btc: Bitcoin::from(Sats::new(undecided)),
        };
        Ok(Bytes::from(serde_json::to_vec(&coins)?))
    }
}
