use std::ops::Range;

use crate::{
    HistogramRaw,
    scale::{BINS_PER_DECADE, NUM_BINS, PARTS, dollars_bin_offset},
};

/// The amounts people pay in, in dollars, that the oracle listens to.
pub const ROUND_DOLLARS: [f64; 19] = [
    1.0, 2.0, 3.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 50.0, 100.0, 150.0, 200.0, 300.0, 500.0,
    1000.0, 2000.0, 5000.0, 10000.0,
];

/// How many bins from $100's an amount of `dollars` lands: a price's bin is where $100 lands.
pub fn offset_from_100(dollars: f64) -> f64 {
    dollars_bin_offset(dollars / 100.0)
}

/// One value per price in a decade, by its bin modulo [`BINS_PER_DECADE`]: the pattern of round
/// dollars repeats at ten times the price, so it can't tell the decade. The last price does.
pub type Decade = [f64; BINS_PER_DECADE];

/// How far the smallest and the largest amount land from $100's bin: two decades.
const FURTHEST_AMOUNT: usize = 2 * BINS_PER_DECADE;
/// The bins a decade of prices' amounts land in, and the one above.
const SPAN: usize = 2 * FURTHEST_AMOUNT + BINS_PER_DECADE + 1;
/// How many bins either side of an amount are its surroundings.
const SURROUNDINGS: usize = 12;
/// Payments an amount can count for beyond its surroundings, however many there are: one service
/// paying the same amount many times has one voice.
const HEARD: f64 = 2.0;
/// Payments' worth of doubt: an amount seen a few times where none are usual is weak evidence.
const DOUBT: f64 = 3.0;
/// Times its surroundings an amount can count for, before [`HEARD`].
const CEILING: f64 = 1.0;
/// Payments always taken as usual, where a window has none.
const LEAST_USUAL: f64 = 0.02;

/// How well a block's payments fit each price within half a decade of bin `from`: for each round
/// dollar amount, how far its payments stand over (or fall short of) what is usual around it in
/// the window's blocks, relative to that.
pub fn evidence(block: &HistogramRaw, window: &HistogramRaw, from: usize) -> Decade {
    let first = decade_around(from).start;
    // (From here on, bins count from where the smallest amount lands at the decade's first price.)
    let start = first - FURTHEST_AMOUNT;
    let mut usual = [0.0; SPAN];
    let mut heard = [0.0; SPAN];
    let mut weight = [0.0; SPAN];
    let share = payments(block.iter().sum())
        / (f64::from(window.iter().sum::<u32>().max(1)) * (2 * SURROUNDINGS + 1) as f64);
    let mut around: u32 = window[start - SURROUNDINGS..start + SURROUNDINGS]
        .iter()
        .sum();
    for at in 0..SPAN {
        let bin = start + at;
        around += window[bin + SURROUNDINGS];
        usual[at] = f64::from(around) * share + LEAST_USUAL;
        around -= window[bin - SURROUNDINGS];
        heard[at] = payments(block[bin]).min(CEILING * usual[at] + HEARD);
        weight[at] = 1.0 / (usual[at] + DOUBT);
    }

    let mut fits = [0.0; BINS_PER_DECADE];
    for offset in ROUND_DOLLARS.map(offset_from_100) {
        // (An amount lands between two bins: its payments are read there as they were split.)
        let lands = offset + FURTHEST_AMOUNT as f64;
        let (low, above) = (lands as usize, lands.fract());
        let (heard, usual, weight) = (&heard[low..], &usual[low..], &weight[low..]);
        for (at, fit) in fits.iter_mut().enumerate() {
            let count = heard[at] * (1.0 - above) + heard[at + 1] * above;
            *fit += (count - usual[at]) * weight[at];
        }
    }
    fits.rotate_right(first % BINS_PER_DECADE);
    fits
}

/// The bins within half a decade of `from`: each price of a decade once. Kept to where every round
/// dollar amount's bin, and its surroundings, lie inside the histogram: prices of $4 to $25 million.
pub fn decade_around(from: usize) -> Range<usize> {
    let first = from.saturating_sub(BINS_PER_DECADE / 2).clamp(
        FURTHEST_AMOUNT + SURROUNDINGS,
        NUM_BINS - FURTHEST_AMOUNT - SURROUNDINGS - BINS_PER_DECADE - 1,
    );
    first..first + BINS_PER_DECADE
}

fn payments(parts: u32) -> f64 {
    f64::from(parts) / f64::from(PARTS)
}
