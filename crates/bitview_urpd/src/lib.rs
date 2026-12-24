//! URPD reconstruction and derived metrics from the canonical UTXO set history.
mod density_band;
mod metrics;
mod price_place;
mod projected_bucket;
mod projection;

use bitview_primitives::Version;

/// Computation revision shared by consumers of weighted URPD buckets.
pub const COMPUTE_VERSION: Version = Version::TWO;

pub use bitview_primitives::COST_BASIS_PRICE_DIGITS;
pub use density_band::DensityBand;
pub use metrics::{CostBasisScratch, CostBasisVecs, cost_basis_consumer};
pub use projected_bucket::ProjectedBucket;

mod urpd_history;
mod urpd_walk;
pub use urpd_history::{SharedUrpd, UrpdCells, UrpdHistory, UrpdTiles, UrpdTotal};
pub use urpd_walk::{UrpdConsumer, UrpdWalk, UrpdWalkConsumer};
