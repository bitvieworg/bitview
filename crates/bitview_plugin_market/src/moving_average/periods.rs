use bitview_primitives::choices;
use bitview_traversable::Traversable;

/// Declares every moving-average period once: field, id suffix and span in days. `every` period is
/// averaged both ways ([`Periods`]), `sma_only` ones only as simple averages ([`SmaPeriods`]), which
/// the Pi cycle serves, so the table itself hides them.
macro_rules! periods {
    (
        every: { $($(#[$doc:meta])* $field:ident: $suffix:literal = $days:expr, $word:literal, $lead:literal;)* }
        sma_only: { $($only:tt)* }
    ) => {
        table!(
            /// The exponential averages' periods.
            #[traversable(choice = choices::TIME)]
            Periods { $($(#[$doc])* #[traversable(lead = $lead, choice = $word)] $field: $suffix = $days,)* }
        );
        // (Only a simple average is over its days: an exponential one's weights reach back to the first price.)
        table!(
            /// The simple averages' periods: [`Periods`]' and the Pi cycle top's.
            #[traversable(choice = choices::TIME)]
            SmaPeriods { $($(#[$doc])* #[traversable(window = Days($days), choice = $word)] $field: $suffix = $days,)* $($only)* }
        );
    };
}

macro_rules! table {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $field:ident: $suffix:literal = $days:expr,)* }) => {
        #[derive(Clone, Traversable)]
        $(#[$meta])*
        pub struct $name<T> {
            $($(#[$doc])* pub $field: T,)*
        }

        impl<T> $name<T> {
            /// One value per period from its id suffix and span in days.
            pub fn try_from_fn<E>(
                mut create: impl FnMut(&'static str, usize) -> Result<T, E>,
            ) -> Result<Self, E> {
                Ok(Self {
                    $($field: create($suffix, $days)?,)*
                })
            }

            /// Each period's span in days and value.
            pub fn iter_mut(&mut self) -> impl Iterator<Item = (usize, &mut T)> {
                [$(($days, &mut self.$field),)*].into_iter()
            }
        }
    };
}

periods! {
    every: {
        /// Uses a trailing 7-day span.
        _1w: "1w" = 7, "a week", "7-day exponential average.";
        /// Uses a trailing 8-day span.
        _8d: "8d" = 8, "8 days", "8-day exponential average.";
        /// Uses a trailing 13-day span.
        _13d: "13d" = 13, "13 days", "13-day exponential average.";
        /// Uses a trailing 21-day span.
        _21d: "21d" = 21, "21 days", "21-day exponential average.";
        /// Uses a trailing 30-day span.
        _1m: "1m" = 30, "a month", "30-day exponential average.";
        /// Uses a trailing 34-day span.
        _34d: "34d" = 34, "34 days", "34-day exponential average.";
        /// Uses a trailing 50-day span.
        _50d: "50d" = 50, "50 days", "50-day exponential average.";
        /// Uses a trailing 55-day span.
        _55d: "55d" = 55, "55 days", "55-day exponential average.";
        /// Uses a trailing 89-day span.
        _89d: "89d" = 89, "89 days", "89-day exponential average.";
        /// Uses a trailing 144-day span.
        _144d: "144d" = 144, "144 days", "144-day exponential average.";
        /// Uses a trailing 200-day span.
        _200d: "200d" = 200, "200 days", "200-day exponential average.";
        /// Uses a trailing 365-day span.
        _1y: "1y" = 365, "a year", "365-day exponential average.";
        /// Uses a trailing 730-day span.
        _2y: "2y" = 2 * 365, "2 years", "730-day exponential average.";
        /// Uses a trailing 1,400-day span.
        _200w: "200w" = 200 * 7, "200 weeks", "1,400-day exponential average.";
        /// Uses a trailing 1,460-day span.
        _4y: "4y" = 4 * 365, "4 years", "1,460-day exponential average.";
    }
    sma_only: {
        #[traversable(hidden)]
        _111d: "111d" = 111,
        #[traversable(hidden)]
        _350d: "350d" = 350,
    }
}
