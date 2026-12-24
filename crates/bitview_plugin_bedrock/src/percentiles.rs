use bitview_primitives::BoundedRatio;
use bitview_traversable::Traversable;

#[derive(Clone, Copy, Traversable)]
#[traversable(choice = "Share of its history", opens = p95)]
pub struct Percentiles<T> {
    /// Uses the 95th percentile of the version's loss-share history.
    #[traversable(lead = "95% of them.", choice = "95%")]
    pub p95: T,
    /// Uses the 98th percentile of the version's loss-share history.
    #[traversable(lead = "98% of them.", choice = "98%")]
    pub p98: T,
    /// Uses the 99th percentile of the version's loss-share history.
    #[traversable(lead = "99% of them.", choice = "99%")]
    pub p99: T,
    /// Uses the 99.5th percentile of the version's loss-share history.
    #[traversable(lead = "99.5% of them.", choice = "99.5%")]
    pub p99_5: T,
    /// Uses the 99.9th percentile of the version's loss-share history.
    #[traversable(lead = "99.9% of them.", choice = "99.9%")]
    pub p99_9: T,
    /// Uses the 99.99th percentile of the version's loss-share history.
    #[traversable(lead = "99.99% of them.", choice = "99.99%")]
    pub p99_99: T,
    /// Uses the 99.999th percentile of the version's loss-share history.
    #[traversable(lead = "99.999% of them.", choice = "99.999%")]
    pub p99_999: T,
}

collection!(LossPercentileId for Percentiles {
    P95 => p95,
    P98 => p98,
    P99 => p99,
    P99_5 => p99_5,
    P99_9 => p99_9,
    P99_99 => p99_99,
    P99_999 => p99_999,
});

impl Percentiles<BoundedRatio> {
    pub fn undefined() -> Self {
        Self::from_fn(|_| BoundedRatio::NAN)
    }

    /// Whether a version's thresholds are defined: all of them are, or none.
    pub fn is_defined(&self) -> bool {
        !self.p95.is_nan()
    }
}

/// The low tail of a version's share in profit: the same cut-offs as [`Percentiles`], read from
/// the profit side. Each is the complement of the loss threshold at the matching rank, so the
/// floors sit where the share in profit reaches it.
#[derive(Clone, Traversable)]
#[traversable(choice = "Share of its history", opens = p5)]
pub struct ProfitPercentiles<T> {
    /// The complement of the 95th-percentile loss-share threshold.
    #[traversable(lead = "5% of them.", choice = "5%")]
    pub p5: T,
    /// The complement of the 98th-percentile loss-share threshold.
    #[traversable(lead = "2% of them.", choice = "2%")]
    pub p2: T,
    /// The complement of the 99th-percentile loss-share threshold.
    #[traversable(lead = "1% of them.", choice = "1%")]
    pub p1: T,
    /// The complement of the 99.5th-percentile loss-share threshold.
    #[traversable(lead = "0.5% of them.", choice = "0.5%")]
    pub p0_5: T,
    /// The complement of the 99.9th-percentile loss-share threshold.
    #[traversable(lead = "0.1% of them.", choice = "0.1%")]
    pub p0_1: T,
    /// The complement of the 99.99th-percentile loss-share threshold.
    #[traversable(lead = "0.01% of them.", choice = "0.01%")]
    pub p0_01: T,
    /// The complement of the 99.999th-percentile loss-share threshold.
    #[traversable(lead = "0.001% of them.", choice = "0.001%")]
    pub p0_001: T,
}

collection!(ProfitPercentileId for ProfitPercentiles {
    P5 => p5,
    P2 => p2,
    P1 => p1,
    P0_5 => p0_5,
    P0_1 => p0_1,
    P0_01 => p0_01,
    P0_001 => p0_001,
});

impl ProfitPercentileId {
    /// The loss percentile whose threshold this one complements.
    pub const fn loss(self) -> LossPercentileId {
        match self {
            Self::P5 => LossPercentileId::P95,
            Self::P2 => LossPercentileId::P98,
            Self::P1 => LossPercentileId::P99,
            Self::P0_5 => LossPercentileId::P99_5,
            Self::P0_1 => LossPercentileId::P99_9,
            Self::P0_01 => LossPercentileId::P99_99,
            Self::P0_001 => LossPercentileId::P99_999,
        }
    }
}
