use std::{array, cmp::Ordering};

use bitview_cohort::{
    AGE_RANGE_COUNT, AGE_RANGE_IDS, AgeAggregate, AgeAggregateId, AgeRange, AgeRangeId,
};
use bitview_primitives::{
    BoundedRatio, CentsCompact, CostBasisByPercentile, PERCENTILES, PERCENTILES_LEN,
    PartsPerMillion32,
};
use bitview_vecs::Density;
use bitview_primitives::{Cents, Sats};

use crate::{
    COST_BASIS_PRICE_DIGITS, DensityBand, UrpdCells, price_place::TILE_SHIFT,
    projection::age_mask, urpd_history::UrpdTiles,
};

const COHORTS: usize = AgeAggregateId::ALL.len();
const SCALE: u128 = BoundedRatio::SCALE as u128;

/// One block's statistics and densities for one cohort.
#[cfg_attr(debug_assertions, derive(Debug, PartialEq))]
pub(super) struct CohortBlock {
    pub cost_basis: CostBasisByPercentile,
    pub supply_density: Density<PartsPerMillion32>,
    pub capital_density: Density<PartsPerMillion32>,
}

/// Reusable scratch buffers for tiled end-floor cost-basis percentile and density evaluation.
#[derive(Default)]
pub struct MetricBuckets {
    prefix: Vec<[Totals; COHORTS]>,
    cache: TileCache,
}

#[derive(Clone, Copy, Default)]
struct Totals {
    sats: u128,
    value: u128,
}

impl Totals {
    fn add(&mut self, price: u128, sats: u128) {
        self.sats += sats;
        self.value += price * sats;
    }
}

/// The part of a row's `sats` in profit. The rows hold creation prices rounded to the grid, so the
/// spot's own row, at `mid`, holds coins from both sides of the spot: its part is what the cohort
/// has in profit at the exact price, less the coins of the rows before it.
fn row_in_profit(price: u128, mid: u128, sats: u128, in_profit: u128, before: u128) -> u128 {
    match price.cmp(&mid) {
        Ordering::Less => sats,
        Ordering::Equal => {
            // The supply in loss comes from another series, rounded to a whole satoshi.
            debug_assert!(
                before <= in_profit + SCALE && in_profit <= before + sats + SCALE,
                "{in_profit} in profit, but {before} before the spot's row and {sats} in it"
            );
            in_profit.saturating_sub(before).min(sats)
        }
        Ordering::Greater => 0,
    }
}

#[derive(Default)]
struct TileCache {
    rows: Vec<(usize, CentsCompact, [u128; COHORTS])>,
    spans: Vec<Option<(usize, usize)>>,
    touched: Vec<usize>,
}

struct TileInputs<'a> {
    cells: &'a UrpdCells,
    weights: &'a [u32; AGE_RANGE_COUNT],
    cohorts: &'a [u32; COHORTS],
    active_ages: u32,
}

impl TileCache {
    fn reset(&mut self, num_tiles: usize) {
        if self.spans.len() < num_tiles {
            self.spans.resize(num_tiles, None);
        }
        for tile in self.touched.drain(..) {
            self.spans[tile] = None;
        }
        self.rows.clear();
    }

    fn rows_for(
        &mut self,
        inputs: &TileInputs<'_>,
        tile: usize,
    ) -> &[(usize, CentsCompact, [u128; COHORTS])] {
        let (start, end) = match self.spans[tile] {
            Some(span) => span,
            None => {
                let start = self.rows.len();
                inputs.cells.project_tile_scaled(
                    tile,
                    inputs.weights,
                    inputs.cohorts,
                    inputs.active_ages,
                    |raw_row, price, sats| self.rows.push((raw_row, price, sats)),
                );
                let span = (start, self.rows.len());
                self.spans[tile] = Some(span);
                self.touched.push(tile);
                span
            }
        };
        &self.rows[start..end]
    }
}

impl MetricBuckets {
    /// Computes every cohort's exact end-floor percentiles and densities from `tiles`'s 64-row
    /// integer summaries, expanding only the tiles containing a percentile or the `±5%` band.
    /// `in_loss` is each cohort's weighted supply in loss, at the exact price.
    pub(super) fn compute(
        &mut self,
        cells: &UrpdCells,
        tiles: &UrpdTiles,
        weights: &AgeRange<BoundedRatio>,
        age_ranges: [&[AgeRangeId]; COHORTS],
        spot: Cents,
        in_loss: [Sats; COHORTS],
    ) -> AgeAggregate<CohortBlock> {
        let result = self.compute_inner(cells, tiles, weights, age_ranges, spot, in_loss);
        #[cfg(debug_assertions)]
        debug_assert_eq!(
            result,
            full_scan_reference(cells, weights, age_ranges, spot, in_loss),
            "tiled end-floor metrics must match independent full-scan end-floor"
        );
        result
    }

    fn compute_inner(
        &mut self,
        cells: &UrpdCells,
        tiles: &UrpdTiles,
        weights: &AgeRange<BoundedRatio>,
        age_ranges: [&[AgeRangeId]; COHORTS],
        spot: Cents,
        in_loss: [Sats; COHORTS],
    ) -> AgeAggregate<CohortBlock> {
        let w_u32 = AGE_RANGE_IDS.map(|age| age.select(weights).inner());
        let cohorts = age_ranges.map(age_mask);
        let nonzero_weights = w_u32
            .iter()
            .enumerate()
            .fold(0u32, |mask, (age, &w)| if w != 0 { mask | (1 << age) } else { mask });
        let active_ages = cohorts.iter().fold(0, |union, &mask| union | mask) & nonzero_weights;
        let num_tiles = tiles.ages.len();

        // Exact BoundedRatio-scaled integer prefix sums over the 64-row tiles.
        self.prefix.clear();
        self.prefix.reserve(num_tiles + 1);
        let mut running = [Totals::default(); COHORTS];
        self.prefix.push(running);
        for ((&tile_ages, ts_row), tv_row) in
            tiles.ages.iter().zip(&tiles.sats).zip(&tiles.value)
        {
            let mut occ = tile_ages & active_ages;
            while occ != 0 {
                let age = occ.trailing_zeros() as usize;
                occ &= occ - 1;
                let w = u128::from(w_u32[age]);
                let s_contrib = u128::from(ts_row[age]) * w;
                let v_contrib = tv_row[age] * w;
                let age_bit = 1u32 << age;
                for (run, &cohort) in running.iter_mut().zip(&cohorts) {
                    if cohort & age_bit != 0 {
                        run.sats += s_contrib;
                        run.value += v_contrib;
                    }
                }
            }
            self.prefix.push(running);
        }

        self.cache.reset(num_tiles);
        let inputs = TileInputs {
            cells,
            weights: &w_u32,
            cohorts: &cohorts,
            active_ages,
        };

        let by_coin: [_; COHORTS] =
            array::from_fn(|c| self.resolve_percentiles(&inputs, c, |t| t.sats, |_, s| s));
        let by_dollar: [_; COHORTS] = array::from_fn(|c| {
            self.resolve_percentiles(&inputs, c, |t| t.value, |p, s| p.as_u128() * s)
        });

        let band_sums = DensityBand::new(spot).map(|band| {
            let (numer_in, denom_in) = band.first_inside();
            let (numer_ab, denom_ab) = band.first_above();
            let mid = u128::from(band.spot().round_to_significant(COST_BASIS_PRICE_DIGITS));
            let r_lower = cells.raw_row_partition_point(|p| p.as_u128() * denom_in < numer_in);
            let r_upper = cells.raw_row_partition_point(|p| p.as_u128() * denom_ab < numer_ab);
            let mut below = [Totals::default(); COHORTS];
            let mut above = [Totals::default(); COHORTS];
            if r_lower < r_upper {
                let t_start = r_lower >> TILE_SHIFT;
                let in_profit: [u128; COHORTS] = array::from_fn(|c| {
                    running[c].sats.saturating_sub(in_loss[c].as_u128() * SCALE)
                });
                let mut before = self.prefix[t_start].map(|totals| totals.sats);
                let t_end = (r_upper - 1) >> TILE_SHIFT;
                debug_assert!(t_end < num_tiles);
                for (offset, &tile_ages) in tiles.ages[t_start..=t_end].iter().enumerate() {
                    if tile_ages & active_ages == 0 {
                        continue;
                    }
                    let tile = t_start + offset;
                    for &(raw_row, price, row_sats) in self.cache.rows_for(&inputs, tile) {
                        if raw_row >= r_upper {
                            break;
                        }
                        let price = price.as_u128();
                        for (c, &sats) in row_sats.iter().enumerate() {
                            if raw_row >= r_lower {
                                let part =
                                    row_in_profit(price, mid, sats, in_profit[c], before[c]);
                                below[c].add(price, part);
                                above[c].add(price, sats - part);
                            }
                            before[c] += sats;
                        }
                    }
                }
            }
            (below, above)
        });

        AgeAggregate::from_fn(|id| {
            let c = id.index();
            let (supply_density, capital_density) = match band_sums {
                Some((below, above)) => (
                    Density::from_sums(
                        running[c].sats / SCALE,
                        below[c].sats / SCALE,
                        above[c].sats / SCALE,
                    ),
                    Density::from_sums(
                        running[c].value / SCALE,
                        below[c].value / SCALE,
                        above[c].value / SCALE,
                    ),
                ),
                None => (Density::NAN, Density::NAN),
            };
            CohortBlock {
                cost_basis: CostBasisByPercentile {
                    by_coin: by_coin[c],
                    by_dollar: by_dollar[c],
                },
                supply_density,
                capital_density,
            }
        })
    }

    fn resolve_percentiles(
        &mut self,
        inputs: &TileInputs<'_>,
        cohort: usize,
        get: impl Fn(Totals) -> u128,
        row_inc: impl Fn(CentsCompact, u128) -> u128,
    ) -> [Cents; PERCENTILES_LEN] {
        let mut out = [Cents::NAN; PERCENTILES_LEN];
        let total = get(self.prefix[self.prefix.len() - 1][cohort]) / SCALE;
        if total == 0 {
            return out;
        }
        let mut cached_tile = usize::MAX;
        let mut running = 0u128;
        let mut row_idx = 0usize;
        for (p_idx, &pct) in PERCENTILES.iter().enumerate() {
            let rank = (total * u128::from(pct)).div_ceil(100);
            let threshold = rank * SCALE;
            let tile = self.prefix[1..].partition_point(|row| get(row[cohort]) < threshold);
            debug_assert!(tile < self.prefix.len() - 1);
            if tile != cached_tile {
                cached_tile = tile;
                running = get(self.prefix[tile][cohort]);
                row_idx = 0;
            }
            let rows = self.cache.rows_for(inputs, tile);
            while row_idx < rows.len() {
                let (_, price, row_sats) = rows[row_idx];
                let next = running + row_inc(price, row_sats[cohort]);
                if next >= threshold {
                    out[p_idx] = price.into();
                    break;
                }
                running = next;
                row_idx += 1;
            }
            debug_assert!(!out[p_idx].is_nan());
        }
        out
    }
}

#[cfg(debug_assertions)]
fn full_scan_reference(
    cells: &UrpdCells,
    weights: &AgeRange<BoundedRatio>,
    age_ranges: [&[AgeRangeId]; COHORTS],
    spot: Cents,
    in_loss: [Sats; COHORTS],
) -> AgeAggregate<CohortBlock> {
    let w_u32 = AGE_RANGE_IDS.map(|age| age.select(weights).inner());
    let cohorts = age_ranges.map(age_mask);
    let active_ages = cohorts.iter().fold(0, |union, &mask| union | mask);
    let mut rows = Vec::new();
    let mut totals = [Totals::default(); COHORTS];
    cells.project_rows_scaled(
        0..cells.raw_row_count(),
        &w_u32,
        &cohorts,
        active_ages,
        |_, price, row_sats| {
            let price_u128 = price.as_u128();
            for (tot, &s) in totals.iter_mut().zip(&row_sats) {
                tot.add(price_u128, s);
            }
            rows.push((price, row_sats));
        },
    );
    let thresholds = |scaled_total: u128| {
        let total = scaled_total / SCALE;
        PERCENTILES.map(|pct| (total * u128::from(pct)).div_ceil(100) * SCALE)
    };
    let coin_thresholds = totals.map(|t| thresholds(t.sats));
    let dollar_thresholds = totals.map(|t| thresholds(t.value));
    let mut by_coin = [[Cents::NAN; PERCENTILES_LEN]; COHORTS];
    let mut by_dollar = [[Cents::NAN; PERCENTILES_LEN]; COHORTS];
    let mut coin_idx = totals.map(|t| if t.sats < SCALE { PERCENTILES_LEN } else { 0 });
    let mut dollar_idx = totals.map(|t| if t.value < SCALE { PERCENTILES_LEN } else { 0 });
    let band = DensityBand::new(spot).map(|b| {
        let mid = u128::from(b.spot().round_to_significant(COST_BASIS_PRICE_DIGITS));
        (b.first_inside(), mid, b.first_above())
    });
    let mut below = [Totals::default(); COHORTS];
    let mut above = [Totals::default(); COHORTS];
    // The coins under the band, and in the spot's own row.
    let mut under = [0; COHORTS];
    let mut at_spot = [0; COHORTS];
    let mut running = [Totals::default(); COHORTS];
    for &(price, row_sats) in &rows {
        let price_u128 = price.as_u128();
        for (c, &s) in row_sats.iter().enumerate() {
            if let Some(((n_in, d_in), mid, (n_ab, d_ab))) = band {
                if price_u128 * d_in < n_in {
                    under[c] += s;
                } else if price_u128 == mid {
                    at_spot[c] += s;
                } else if price_u128 < mid {
                    below[c].add(price_u128, s);
                } else if price_u128 * d_ab < n_ab {
                    above[c].add(price_u128, s);
                }
            }
            running[c].add(price_u128, s);
            while coin_idx[c] < PERCENTILES_LEN
                && running[c].sats >= coin_thresholds[c][coin_idx[c]]
            {
                by_coin[c][coin_idx[c]] = price.into();
                coin_idx[c] += 1;
            }
            while dollar_idx[c] < PERCENTILES_LEN
                && running[c].value >= dollar_thresholds[c][dollar_idx[c]]
            {
                by_dollar[c][dollar_idx[c]] = price.into();
                dollar_idx[c] += 1;
            }
        }
    }
    AgeAggregate::from_fn(|id| {
        let c = id.index();
        let (supply_density, capital_density) = if let Some((_, mid, _)) = band {
            // All in profit, less what is under the band and what the rows before the spot's hold.
            let part = (totals[c].sats)
                .saturating_sub(in_loss[c].as_u128() * SCALE + under[c] + below[c].sats)
                .min(at_spot[c]);
            below[c].add(mid, part);
            above[c].add(mid, at_spot[c] - part);
            (
                Density::from_sums(
                    totals[c].sats / SCALE,
                    below[c].sats / SCALE,
                    above[c].sats / SCALE,
                ),
                Density::from_sums(
                    totals[c].value / SCALE,
                    below[c].value / SCALE,
                    above[c].value / SCALE,
                ),
            )
        } else {
            (Density::NAN, Density::NAN)
        };
        CohortBlock {
            cost_basis: CostBasisByPercentile {
                by_coin: by_coin[c],
                by_dollar: by_dollar[c],
            },
            supply_density,
            capital_density,
        }
    })
}
