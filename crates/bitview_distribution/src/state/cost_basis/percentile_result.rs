use bitview_primitives::PERCENTILES_LEN;
use bitview_primitives::Cents;

#[derive(Default)]
pub struct PercentileResult {
    pub sat_prices: [Cents; PERCENTILES_LEN],
    pub usd_prices: [Cents; PERCENTILES_LEN],
}
