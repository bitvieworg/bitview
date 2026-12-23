#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How a series' values combine over time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Accumulation {
    /// An amount per block or transaction, and at a time-period index, where the series has one,
    /// the period's total (a block's fees, a day's): sum it over any other window.
    Flow,
    /// A state at each point (a price, the supply held, a ratio): read it at a point.
    Level,
    /// Already a running total since the start of the chain: its flow over a window is its difference across it.
    Cumulative,
}

impl Accumulation {
    /// A series without periods that declares none is read at a point. One with periods has its
    /// period word's (`bitview_traversable::PeriodWord`), and must have a word.
    pub const UNDECLARED: Self = Self::Level;
}
