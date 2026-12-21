use std::io::{BufRead, BufReader};

use bitview_primitives::{Cents, Dollars};
use flate2::read::GzDecoder;

use crate::config::START_HEIGHT_SLOW;

/// First height with a nonzero baked price (block 74,641, August 2010): the tape is zero before
/// the first exchange price.
pub const FIRST_PRICE_HEIGHT: usize = 74_641;

/// Pre-oracle dollar prices at each block's time, one per line, heights 0..START_HEIGHT_SLOW, made
/// by `generate-prices.js` (its header says how), gzip-compressed at build time. The oracle's seed,
/// height 339,999, keeps the price its measured path starts from.
static PRICES_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/prices.txt.gz"));

/// Baked pre-oracle prices starting at `start_height`, as a one-pass iterator.
pub fn pre_oracle_prices_from(start_height: usize) -> impl Iterator<Item = Cents> {
    BufReader::new(GzDecoder::new(PRICES_GZ))
        .lines()
        .take(START_HEIGHT_SLOW)
        .skip(start_height)
        .map(|line| parse_price_cents(&line.expect("invalid baked oracle prices stream")))
}

fn parse_price_cents(line: &str) -> Cents {
    Cents::from(Dollars::from(
        line.parse::<f64>().expect("invalid baked oracle price"),
    ))
}
