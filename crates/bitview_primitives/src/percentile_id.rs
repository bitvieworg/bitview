//! Percentile families, each declared once as a table: `percentile_id!` generates the id enum
//! and values here, and `bitview_vecs` builds its per-percentile collections from the same rows.

/// The standard percentiles: calls `$callback! { [$args] Id, VALUES: [type; LEN]; rows }`, one
/// `Variant => suffix, value, "doc", "lead";` row per percentile in ascending order. The lead ends
/// the sentence of the measure the percentile is of ("... was bought below, about" "25%.").
#[macro_export]
macro_rules! percentile_table {
    ($callback:ident $(, $arg:tt)*) => {
        $callback! {
            [$($arg)*] PercentileId, PERCENTILES: [u8; PERCENTILES_LEN];
            P5 => p5, 5, "Uses the 5th percentile.", "5%.";
            P10 => p10, 10, "Uses the 10th percentile.", "10%.";
            P15 => p15, 15, "Uses the 15th percentile.", "15%.";
            P20 => p20, 20, "Uses the 20th percentile.", "20%.";
            P25 => p25, 25, "Uses the 25th percentile.", "25%.";
            P30 => p30, 30, "Uses the 30th percentile.", "30%.";
            P35 => p35, 35, "Uses the 35th percentile.", "35%.";
            P40 => p40, 40, "Uses the 40th percentile.", "40%.";
            P45 => p45, 45, "Uses the 45th percentile.", "45%.";
            Median => median, 50, "Uses the 50th percentile (median).", "50%.";
            P55 => p55, 55, "Uses the 55th percentile.", "55%.";
            P60 => p60, 60, "Uses the 60th percentile.", "60%.";
            P65 => p65, 65, "Uses the 65th percentile.", "65%.";
            P70 => p70, 70, "Uses the 70th percentile.", "70%.";
            P75 => p75, 75, "Uses the 75th percentile.", "75%.";
            P80 => p80, 80, "Uses the 80th percentile.", "80%.";
            P85 => p85, 85, "Uses the 85th percentile.", "85%.";
            P90 => p90, 90, "Uses the 90th percentile.", "90%.";
            P95 => p95, 95, "Uses the 95th percentile.", "95%.";
        }
    };
}

/// The rarity meter's percentiles, in ascending order; rows as in [`percentile_table!`]. The
/// interior rows are quantiles in a component's bands and interpolations in the combined
/// meter's, so their descriptions name the band alone. Their leads open a sentence each kind of
/// band ends.
#[macro_export]
macro_rules! rarity_percentile_table {
    ($callback:ident $(, $arg:tt)*) => {
        $callback! {
            [$($arg)*] RarityPercentileId, RARITY_PERCENTILES: [f64; RARITY_PERCENTILES_LEN];
            P0_1 => p0_1, 0.001, "Uses the 0.1% quantile.", "The 0.1% rarity band:";
            P0_5 => p0_5, 0.005, "Uses the 0.5% quantile.", "The 0.5% rarity band:";
            P1 => p1, 0.01, "Uses the 1% quantile.", "The 1% rarity band:";
            P2 => p2, 0.02, "Uses the 2% quantile.", "The 2% rarity band:";
            P5 => p5, 0.05, "Uses the 5% quantile.", "The 5% rarity band:";
            P10 => p10, 0.10, "The 10% band.", "The 10% rarity band:";
            P20 => p20, 0.20, "The 20% band.", "The 20% rarity band:";
            P30 => p30, 0.30, "The 30% band.", "The 30% rarity band:";
            P40 => p40, 0.40, "The 40% band.", "The 40% rarity band:";
            Median => median, 0.50, "The 50% band.", "The middle (50%) rarity band:";
            P60 => p60, 0.60, "The 60% band.", "The 60% rarity band:";
            P70 => p70, 0.70, "The 70% band.", "The 70% rarity band:";
            P80 => p80, 0.80, "The 80% band.", "The 80% rarity band:";
            P90 => p90, 0.90, "The 90% band.", "The 90% rarity band:";
            P95 => p95, 0.95, "Uses the 95% quantile.", "The 95% rarity band:";
            P98 => p98, 0.98, "Uses the 98% quantile.", "The 98% rarity band:";
            P99 => p99, 0.99, "Uses the 99% quantile.", "The 99% rarity band:";
            P99_5 => p99_5, 0.995, "Uses the 99.5% quantile.", "The 99.5% rarity band:";
            P99_9 => p99_9, 0.999, "Uses the 99.9% quantile.", "The 99.9% rarity band:";
        }
    };
}

macro_rules! percentile_id {
    (
        [] $id:ident, $values:ident: [$ty:ty; $len:ident];
        $($variant:ident => $suffix:ident, $value:expr, $doc:literal, $lead:literal;)*
    ) => {
        /// The family's values, in ascending order.
        pub const $values: [$ty; $len] = [$($value),*];

        pub const $len: usize = [$(stringify!($variant)),*].len();

        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum $id {
            $($variant),*
        }

        impl $id {
            /// Every id, in ascending order.
            pub const ALL: [Self; $len] = [$(Self::$variant),*];

            #[inline]
            pub const fn percentile(self) -> $ty {
                $values[self as usize]
            }

            /// Catalog key: `median` for the 50th percentile, `p5`, `p10`, ... otherwise.
            pub const fn suffix(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($suffix)),*
                }
            }

            #[inline]
            pub fn from_fn<T>(f: impl FnMut(Self) -> T) -> [T; $len] {
                Self::ALL.map(f)
            }
        }
    };
}

percentile_table!(percentile_id);
rarity_percentile_table!(percentile_id);

impl RarityPercentileId {
    pub const BOUNDARIES: [Self; 10] = [
        Self::P0_1,
        Self::P0_5,
        Self::P1,
        Self::P2,
        Self::P5,
        Self::P95,
        Self::P98,
        Self::P99,
        Self::P99_5,
        Self::P99_9,
    ];

    pub const fn boundary_index(self) -> Option<usize> {
        match self {
            Self::P0_1 => Some(0),
            Self::P0_5 => Some(1),
            Self::P1 => Some(2),
            Self::P2 => Some(3),
            Self::P5 => Some(4),
            Self::P95 => Some(5),
            Self::P98 => Some(6),
            Self::P99 => Some(7),
            Self::P99_5 => Some(8),
            Self::P99_9 => Some(9),
            _ => None,
        }
    }

    pub const fn is_lower_boundary(self) -> bool {
        matches!(
            self,
            Self::P0_1 | Self::P0_5 | Self::P1 | Self::P2 | Self::P5
        )
    }
}
