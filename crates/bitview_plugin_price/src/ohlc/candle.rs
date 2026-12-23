use std::ops::Range;

use bitview_primitives::OHLCCents;
use bitview_vecs::{AggFold, fold_blocks, priced_range};
use bitview_primitives::{Cents, Height};
use rangeindex::RangeMap;
use vecdb::{ReadableVec, VecIndex};

/// Each period's candle from the spot prices between its boundaries; an empty period carries
/// the preceding close. The zero placeholders before the first price are no prices: a period
/// holding the first price starts its candle there, and one before it is a flat zero candle.
pub(crate) struct Ohlc;

impl Ohlc {
    /// The candle of `prices` over `heights`, flat at the preceding close when it is empty.
    fn candle_from_prices(prices: &[Cents], heights: Range<usize>) -> OHLCCents {
        if heights.is_empty() {
            let close = heights
                .start
                .checked_sub(1)
                .and_then(|height| prices.get(height))
                .copied()
                .unwrap_or_default();
            return OHLCCents::from(close);
        }
        let mut candle = OHLCCents::from(prices[heights.start]);
        for &price in &prices[heights.start + 1..heights.end] {
            candle.high = candle.high.max(price);
            candle.low = candle.low.min(price);
            candle.close = price;
        }
        candle
    }
}

impl AggFold<OHLCCents, Height, Cents> for Ohlc {
    fn try_fold<
        MI: VecIndex,
        S: ReadableVec<Height, Cents> + ?Sized,
        B,
        E,
        F: FnMut(B, OHLCCents) -> Result<B, E>,
    >(
        source: &S,
        mapping: &RangeMap<Height, MI>,
        from: usize,
        to: usize,
        init: B,
        f: F,
    ) -> Result<B, E> {
        let price_len = source.visible_len();
        let priced = |index: usize| priced_range(mapping.range(index, price_len));
        fold_blocks(source, from..to, priced, init, f, Self::candle_from_prices)
    }

    /// Each run of adjacent requested candles shares one read; gaps are skipped.
    fn read_sorted_into<MI: VecIndex, S: ReadableVec<Height, Cents> + ?Sized>(
        source: &S,
        mapping: &RangeMap<Height, MI>,
        indices: &[usize],
        out: &mut Vec<OHLCCents>,
    ) {
        out.reserve(indices.len());
        for run in indices.chunk_by(|a, b| b == &(a + 1)) {
            Self::fold(
                source,
                mapping,
                run[0],
                run[run.len() - 1] + 1,
                (),
                |(), candle| out.push(candle),
            );
        }
    }
}
