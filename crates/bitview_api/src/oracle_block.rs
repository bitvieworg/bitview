use bitview_oracle::{HistogramEma, ROUND_DOLLARS, Tally, offset_from_100};
use bitview_primitives::{BlockHash, Dollars, Height};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The oracle at one block: what it counted (`histogram`, `outputs`), what it found (`bin`, `price`)
/// and how every price stood against that (`scores`, `fit`), by the amounts it listens to
/// (`stencil`).
///
/// Bins are the oracle's log scale of amounts in sats, 200 a decade: amount `sats` is at bin
/// `log10(sats) * 200`, bin 0 at 1 sat to bin 2399 just under 10^12, shared between the two bins it
/// lies between. Read as where $100
/// lands, a bin is a price: `10^(10 - bin / 200)` dollars, higher bins lower prices.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct OracleBlock {
    /// The block's height; live with the mempool, the next block's.
    pub height: Height,
    /// The confirmed block it was read at: this block's hash; live with the mempool, the tip's
    /// (block `height - 1`), the one the mempool is blended onto.
    pub hash: BlockHash,
    /// Whether it's the live reading with the mempool blended in as the next block (`outputs` the
    /// mempool's), rather than a confirmed block's.
    pub mempool: bool,
    /// The price it found, in dollars: `bin` as a price, to the cent.
    pub price: Dollars,
    /// The answer: the bin it picked (as `fit` says), moved to where the payments on the 19 amounts
    /// lie around it. It is the mean of the prices they say, on `histogram`, each amount's payments
    /// divided by the square root of their sum over the seven bins around its place: one counts less
    /// the further it lies from the mean, and not at all from 2 bins on, and the mean is taken again
    /// around its own result until it settles. Further than 1.5 bins from the bin picked, that bin
    /// itself is the answer. `bitview_oracle`'s README has every step.
    pub bin: f64,
    /// The first bin of `scores`: 12 below the block before's answer, rounded, 24 in all.
    pub first_bin: u16,
    /// Each bin's score, from `first_bin` on, unitless: `fit` around the block before's answer.
    pub scores: Vec<f64>,
    /// The smoothed histogram it read the answer on, 2,400 bins: the block's payments and the 11
    /// blocks' before it (live, the mempool's as the next block's), each block's counts weighted
    /// `(1/2)^(age + 1)`, the newest at age 0.
    pub histogram: HistogramEma,
    /// The block's own outputs (live, the mempool's) as the oracle's filter judged them.
    pub outputs: OracleOutputs,
    /// How each price stood once the block was read, the 200 bins of a decade around the block
    /// before's answer (round dollar amounts repeat at ten times the price). Each of the last 12
    /// blocks (fewer before 340,011), this one included, adds, for each of the 19 amounts, how far its payments there stand
    /// over what is usual around that amount, to a limit; each bin moved costs a point, any number of
    /// them from the answer before those blocks to the first of them, at most 3 from each block to
    /// the next. The decade is a circle: past its last bin comes its first. The lowest reads 0. The
    /// bin it picks is the highest once its two neighbours are counted half and a quarter point is
    /// taken off for each bin from the block before's answer; `bin` says where the price lies around
    /// that one.
    pub fit: OracleFit,
    /// The amounts it listens to: each round-dollar amount and where it lands from $100's bin.
    pub stencil: [OracleAmount; ROUND_DOLLARS.len()],
}

/// Scores over a run of bins.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct OracleFit {
    /// The first bin scored.
    pub first_bin: u16,
    /// Each bin's score, from `first_bin` on, unitless.
    pub scores: Vec<f64>,
}

/// One of the stencil's round-dollar amounts.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct OracleAmount {
    /// The amount, in dollars.
    pub dollars: u16,
    /// Its bin minus $100's: `round(log10(dollars / 100) * 200)`.
    pub offset: i16,
}

impl OracleAmount {
    /// The stencil's amounts, smallest first.
    pub fn stencil() -> [Self; ROUND_DOLLARS.len()] {
        ROUND_DOLLARS.map(|dollars| Self {
            dollars: dollars as u16,
            offset: offset_from_100(dollars).round() as i16,
        })
    }
}

/// A block's outputs as the oracle's filter judged them: each skipped one under the first rule
/// that skips it, in the filter's order, and the payments it kept. They add up to the block's
/// outputs.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct OracleOutputs {
    /// The coinbase's: new coins, not payments.
    pub coinbase: u32,
    /// Those of transactions with more outputs than the fan-out cap (250; 100 before height
    /// 630,000): batch payouts.
    pub fan_out: u32,
    /// Those of transactions carrying an OP_RETURN output: data, not payments.
    pub op_return: u32,
    /// Taproot outputs: mostly protocol traffic.
    pub taproot: u32,
    /// Under 1,000 sats.
    pub dust: u32,
    /// Round amounts in bitcoin: three digits or fewer and then zeros, or within 0.1% of 1, 2, 3, 5
    /// or 6 times a power of ten sats.
    pub round_btc: u32,
    /// The rest: the payments it counted.
    pub payments: u32,
}

impl From<Tally> for OracleOutputs {
    fn from(t: Tally) -> Self {
        Self {
            coinbase: t.coinbase,
            fan_out: t.fan_out,
            op_return: t.op_return,
            taproot: t.taproot,
            dust: t.dust,
            round_btc: t.round_btc,
            payments: t.payments,
        }
    }
}
