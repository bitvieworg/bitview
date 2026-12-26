//! Calculation algorithms shared by Bitview plugins.
//!
//! Metric vector ownership and view composition live in bitview_vecs.
mod cohort_accounting;
mod cohort_weight;
mod days;
mod prepare;
mod statistics;
mod tempfile;
mod traits;
mod weighted;

pub use cohort_accounting::{CohortAccounting, collect_age_range};
pub use cohort_weight::{cohort_weight, collect_cohort_weights};
pub use days::{day_closes, prepare_days};
pub use prepare::{
    Inputs, WRITE_INTERVAL, par_waves, prepare_computed, reserve_blocks, run_tail, try_join,
    undo_chunks, undo_tail_start, write_chunks, write_locked,
};
pub use statistics::{
    ComputeRollingStats, DistributionStats, ExactOrderStats, ExtremaWindow, FenwickTree, Retained,
    SortedWindow, compute_rolling_distribution_from_starts, compute_rolling_extrema_from_starts,
    compute_rolling_median_from_starts,
};
pub use tempfile::unlinked_tempfile_in;
pub use traits::{ComputedVecValue, FixedRatio, NumericValue, Quantity};
pub use weighted::{WeightedCohortState, weighted_age_aggregates};
