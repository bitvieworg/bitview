//! Percentile families, each declared once as a table: `percentile_id!` generates the id enum
//! and values here, and `bitview_vecs` builds its per-percentile collections from the same rows.

/// The standard percentiles: calls `$callback! { [$args] Id, VALUES: [type; LEN]; rows }`, one
/// `Variant => suffix, value, "doc", "word", "lead";` row per percentile in ascending order: the word is a
/// button's; the lead ends the sentence of the measure the percentile is of ("... was bought below, about" "25%.").
#[macro_export]
macro_rules! percentile_table {
    ($callback:ident $(, $arg:tt)*) => {
        $callback! {
            [$($arg)*] PercentileId, PERCENTILES: [u8; PERCENTILES_LEN];
            P5 => p5, 5, "Uses the 5th percentile.", "5%", "5%.";
            P10 => p10, 10, "Uses the 10th percentile.", "10%", "10%.";
            P15 => p15, 15, "Uses the 15th percentile.", "15%", "15%.";
            P20 => p20, 20, "Uses the 20th percentile.", "20%", "20%.";
            P25 => p25, 25, "Uses the 25th percentile.", "25%", "25%.";
            P30 => p30, 30, "Uses the 30th percentile.", "30%", "30%.";
            P35 => p35, 35, "Uses the 35th percentile.", "35%", "35%.";
            P40 => p40, 40, "Uses the 40th percentile.", "40%", "40%.";
            P45 => p45, 45, "Uses the 45th percentile.", "45%", "45%.";
            Median => median, 50, "Uses the 50th percentile (median).", "50%", "50%.";
            P55 => p55, 55, "Uses the 55th percentile.", "55%", "55%.";
            P60 => p60, 60, "Uses the 60th percentile.", "60%", "60%.";
            P65 => p65, 65, "Uses the 65th percentile.", "65%", "65%.";
            P70 => p70, 70, "Uses the 70th percentile.", "70%", "70%.";
            P75 => p75, 75, "Uses the 75th percentile.", "75%", "75%.";
            P80 => p80, 80, "Uses the 80th percentile.", "80%", "80%.";
            P85 => p85, 85, "Uses the 85th percentile.", "85%", "85%.";
            P90 => p90, 90, "Uses the 90th percentile.", "90%", "90%.";
            P95 => p95, 95, "Uses the 95th percentile.", "95%", "95%.";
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
            P0_1 => p0_1, 0.001, "Uses the 0.1% quantile.", "0.1%", "At 0.1%,";
            P0_5 => p0_5, 0.005, "Uses the 0.5% quantile.", "0.5%", "At 0.5%,";
            P1 => p1, 0.01, "Uses the 1% quantile.", "1%", "At 1%,";
            P2 => p2, 0.02, "Uses the 2% quantile.", "2%", "At 2%,";
            P5 => p5, 0.05, "Uses the 5% quantile.", "5%", "At 5%,";
            P10 => p10, 0.10, "The 10% band.", "10%", "At 10%,";
            P20 => p20, 0.20, "The 20% band.", "20%", "At 20%,";
            P30 => p30, 0.30, "The 30% band.", "30%", "At 30%,";
            P40 => p40, 0.40, "The 40% band.", "40%", "At 40%,";
            Median => median, 0.50, "The 50% band.", "50%", "At 50%, the middle,";
            P60 => p60, 0.60, "The 60% band.", "60%", "At 60%,";
            P70 => p70, 0.70, "The 70% band.", "70%", "At 70%,";
            P80 => p80, 0.80, "The 80% band.", "80%", "At 80%,";
            P90 => p90, 0.90, "The 90% band.", "90%", "At 90%,";
            P95 => p95, 0.95, "Uses the 95% quantile.", "95%", "At 95%,";
            P98 => p98, 0.98, "Uses the 98% quantile.", "98%", "At 98%,";
            P99 => p99, 0.99, "Uses the 99% quantile.", "99%", "At 99%,";
            P99_5 => p99_5, 0.995, "Uses the 99.5% quantile.", "99.5%", "At 99.5%,";
            P99_9 => p99_9, 0.999, "Uses the 99.9% quantile.", "99.9%", "At 99.9%,";
        }
    };
}

macro_rules! percentile_id {
    (
        [] $id:ident, $values:ident: [$ty:ty; $len:ident];
        $($variant:ident => $suffix:ident, $value:expr, $doc:literal, $word:literal, $lead:literal;)*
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
