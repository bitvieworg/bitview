//! BTC/USD price oracle.
//!
//! Detects round-dollar transaction patterns ($1, $5, $10, ... $10,000) in Bitcoin
//! block outputs to derive the price block by block, starting from a seed price;
//! bundled exchange prices cover the heights before [`START_HEIGHT`].
//!
//! One rule from there on; the filter alone changes, at block 630,000 ([`PaymentFilter`]). Every
//! price of a decade keeps a score: each block adds how well its payments fit that price
//! ([`evidence`]), and moving away from a price costs. The best score is the price's bin, and the
//! payments around it say where in the bin it lies.

use std::{array, collections::VecDeque};

use bitview_primitives::Dollars;

mod accuracy;
mod evidence;
mod filter;
mod histogram;
mod scale;
mod seed;

pub use accuracy::{MEASURED_TO, WorstError, worst_errors};
use evidence::{Decade, decade_around, evidence};
pub use evidence::{ROUND_DOLLARS, offset_from_100};
pub use filter::{PaymentFilter, Skip, Tally};
pub use histogram::Histogram;
pub use scale::PARTS;
use scale::{BINS_PER_DECADE, NUM_BINS};
pub use scale::{
    bin_to_cents, cents_to_bin, dollars_bin_offset, one_dollar_bin, one_dollar_bin_sats,
};
pub use seed::{FIRST_PRICE_HEIGHT, pre_oracle_prices_from};

/// One block's payments per log-scale bin, in [`PARTS`].
pub type HistogramRaw = Histogram<u32, NUM_BINS>;
/// The window's payments per log-scale bin, each block's worth half the next one's.
pub type HistogramEma = Histogram<f64, NUM_BINS>;

/// Oracle algorithm version. Bump on any change that alters computed prices
/// so downstream consumers can invalidate cached results.
pub const VERSION: u32 = 7;

/// First height the oracle computes on-chain. Below it, prices come from
/// [`pre_oracle_prices_from`].
pub const START_HEIGHT: usize = 340_000;

/// Blocks an answer is worked out from, with the answer before the first of them: an oracle that
/// stopped is the same again once these blocks are read.
const WINDOW: usize = 12;
/// Blocks to [`replay`](Oracle::replay) for the state of an oracle that ran throughout: its window,
/// and the blocks each of those was weighed against.
pub const REPLAY: usize = 2 * WINDOW;

/// Bins the way to a price can move from one block of the window to the next. The way into the window
/// has no limit, only its cost, so an answer can lie further from the last one: 248 of 634,803 blocks
/// moved more than 3.5 bins.
const REACH: usize = 3;
/// What each bin between the last answer and another costs that one, in points.
const STAY: f64 = 0.25;
/// Bins either side of the answer whose payments place it: each counts less the further it is.
const READ_WIDTH: f64 = 2.0;
/// Bins the place read can lie from the best one: beyond, the payments speak of another price.
const READ_REACH: f64 = 1.5;

/// How each price of a decade stands after a block: its bin and score, in bin order, the lowest 0.
#[derive(Clone, Debug)]
pub struct Search {
    pub first_bin: usize,
    pub scores: Vec<f64>,
}

/// A block of the window.
#[derive(Clone)]
struct Block {
    /// The answer before it.
    from: usize,
    payments: HistogramRaw,
    fits: Decade,
}

impl Default for Block {
    fn default() -> Self {
        Self {
            from: 0,
            payments: HistogramRaw::default(),
            fits: [0.0; BINS_PER_DECADE],
        }
    }
}

#[derive(Clone)]
pub struct Oracle {
    ref_bin: f64,
    /// The last [`WINDOW`] blocks, oldest first.
    blocks: VecDeque<Box<Block>>,
    /// Their payments, added up.
    window: HistogramRaw,
}

impl Oracle {
    /// An oracle that knows a price and no block yet.
    pub fn new(ref_bin: f64) -> Self {
        Self {
            ref_bin,
            blocks: VecDeque::with_capacity(WINDOW),
            window: HistogramRaw::default(),
        }
    }

    /// Reads the next block's payments; the answer after it.
    pub fn process(&mut self, payments: &HistogramRaw) -> f64 {
        self.push(payments);
        self.ref_bin = self.read(self.best());
        self.ref_bin
    }

    /// Takes in a block whose answer is known: [`REPLAY`] of them bring an oracle back.
    pub fn replay(&mut self, payments: &HistogramRaw, ref_bin: f64) {
        self.push(payments);
        self.ref_bin = ref_bin;
    }

    fn push(&mut self, payments: &HistogramRaw) {
        // (The oldest block's place is the newest one's.)
        let full = self.blocks.len() == WINDOW;
        let mut block = self.blocks.pop_front_if(|_| full).unwrap_or_default();
        for ((sum, new), old) in self
            .window
            .iter_mut()
            .zip(payments.iter())
            .zip(block.payments.iter())
        {
            *sum = *sum + new - old;
        }
        block.from = self.ref_bin.round() as usize;
        block.payments.copy_from_slice(&payments[..]);
        block.fits = evidence(payments, &self.window, block.from);
        self.blocks.push_back(block);
    }

    /// Each price's score: the best way there from the answer before the window, through what its
    /// blocks say. A bin moved costs a point: any number of them to the window's first block, at most
    /// [`REACH`] from each block to the next.
    fn scores(&self) -> Decade {
        let start = self.blocks.front().map_or(0, |block| block.from) % BINS_PER_DECADE;
        let mut scores: Decade = array::from_fn(|bin| {
            let away = bin.abs_diff(start);
            -(away.min(BINS_PER_DECADE - away) as f64)
        });
        for block in &self.blocks {
            // (The decade is a circle: its first and last bins again past its ends.)
            let mut round = [0.0; BINS_PER_DECADE + 2 * REACH];
            round[..REACH].copy_from_slice(&scores[BINS_PER_DECADE - REACH..]);
            round[REACH..][..BINS_PER_DECADE].copy_from_slice(&scores);
            round[REACH + BINS_PER_DECADE..].copy_from_slice(&scores[..REACH]);
            for (away, cost) in (1..=REACH).map(|away| (away, away as f64)) {
                for (bin, score) in scores.iter_mut().enumerate() {
                    let near = round[bin + REACH - away].max(round[bin + REACH + away]);
                    *score = score.max(near - cost);
                }
            }
            scores
                .iter_mut()
                .zip(block.fits)
                .for_each(|(score, fit)| *score += fit);
        }
        scores
    }

    /// The best-placed bin, its neighbours counted half and its way from the last answer charged
    /// again, so that two prices about as good don't take turns.
    fn best(&self) -> usize {
        let scores = self.scores();
        let placed: Decade = array::from_fn(|at| {
            let below = scores[(at + BINS_PER_DECADE - 1) % BINS_PER_DECADE];
            scores[at] + (below + scores[(at + 1) % BINS_PER_DECADE]) / 2.0
        });
        let from = self.ref_bin.round() as usize;
        let worth = |bin: usize| placed[bin % BINS_PER_DECADE] - STAY * bin.abs_diff(from) as f64;
        decade_around(from)
            .fold((from, worth(from)), |best, bin| {
                let worth = worth(bin);
                if worth > best.1 { (bin, worth) } else { best }
            })
            .0
    }

    /// Where the window's payments put the price around `best`: the middle of those on its round
    /// dollar amounts, each amount at its exact place and its weight damped by a root, so that a
    /// loud one doesn't decide alone.
    fn read(&self, best: usize) -> f64 {
        let best = best as f64;
        let mut votes = Vec::with_capacity(ROUND_DOLLARS.len() * 8);
        for offset in ROUND_DOLLARS.map(offset_from_100) {
            let near = |away: f64| (best + offset + away).round().max(0.0) as usize;
            let bins = near(-READ_WIDTH - 1.0)..=near(READ_WIDTH + 1.0).min(NUM_BINS - 1);
            let first = votes.len();
            votes.extend(bins.map(|bin| (bin as f64 - offset, self.smoothed(bin))));
            let root = votes[first..].iter().map(|vote| vote.1).sum::<f64>().sqrt();
            if root > 0.0 {
                votes[first..].iter_mut().for_each(|vote| vote.1 /= root);
            }
        }
        let mut place = best;
        for _ in 0..10 {
            let (mut sum, mut weights) = (0.0, 0.0);
            for &(bin, vote) in &votes {
                let weight = vote * (1.0 - (bin - place).abs() / READ_WIDTH).max(0.0);
                sum += weight * bin;
                weights += weight;
            }
            if weights == 0.0 {
                return best;
            }
            let moved = sum / weights;
            let settled = (moved - place).abs() < 1e-4;
            place = moved;
            if settled {
                break;
            }
        }
        if (place - best).abs() > READ_REACH {
            best
        } else {
            place
        }
    }

    /// The window's payments at a bin, each block's worth half the next one's: what the price is
    /// read on.
    fn smoothed(&self, bin: usize) -> f64 {
        self.blocks.iter().fold(0.0, |sum, block| {
            (sum + f64::from(block.payments[bin]) / f64::from(PARTS)) / 2.0
        })
    }

    /// The window's payments per log-scale bin, smoothed: what the price is read on.
    pub fn ema(&self) -> HistogramEma {
        let mut smoothed = HistogramEma::default();
        smoothed
            .iter_mut()
            .enumerate()
            .for_each(|(bin, n)| *n = self.smoothed(bin));
        smoothed
    }

    /// How each price stood after the last block, within half a decade of the answer before it.
    pub fn search(&self) -> Search {
        let scores = self.scores();
        let lowest = scores.iter().copied().fold(f64::INFINITY, f64::min);
        let from = self
            .blocks
            .back()
            .map_or(self.ref_bin.round() as usize, |block| block.from);
        let bins = decade_around(from);
        Search {
            first_bin: bins.start,
            scores: bins
                .map(|bin| scores[bin % BINS_PER_DECADE] - lowest)
                .collect(),
        }
    }

    /// The current reference bin: the last block's answer.
    pub fn ref_bin(&self) -> f64 {
        self.ref_bin
    }

    pub fn price_dollars(&self) -> Dollars {
        bin_to_cents(self.ref_bin).into()
    }
}
