use bitview_traversable::Traversable;

#[derive(Clone, Default, Traversable)]
pub struct ByLookbackPeriod<T> {
    /// Over the last 24 hours, by block time.
    #[traversable(window = Days(1))]
    _24h: T,
    /// Over the last 7 days, by block time.
    #[traversable(window = Days(7))]
    _1w: T,
    /// Over the last 30 days, by block time.
    #[traversable(window = Days(30))]
    _1m: T,
    /// Over the last 90 days, by block time.
    #[traversable(window = Days(90))]
    _3m: T,
    /// Over the last 180 days, by block time.
    #[traversable(window = Days(180))]
    _6m: T,
    /// Over the last 365 days, by block time.
    #[traversable(window = Days(365))]
    _1y: T,
    /// Over the last 730 days, by block time.
    #[traversable(window = Days(730))]
    _2y: T,
    /// Over the last 1,095 days, by block time.
    #[traversable(window = Days(1095))]
    _3y: T,
    /// Over the last 1,460 days, by block time.
    #[traversable(window = Days(1460))]
    _4y: T,
    /// Over the last 1,825 days, by block time.
    #[traversable(window = Days(1825))]
    _5y: T,
    /// Over the last 2,190 days, by block time.
    #[traversable(window = Days(2190))]
    _6y: T,
    /// Over the last 2,920 days, by block time.
    #[traversable(window = Days(2920))]
    _8y: T,
    /// Over the last 3,650 days, by block time.
    #[traversable(window = Days(3650))]
    _10y: T,
}

impl<T> ByLookbackPeriod<T> {
    /// Builds each period from its name and length in days.
    pub fn from_fn(mut f: impl FnMut(&'static str, usize) -> T) -> Self {
        Self {
            _24h: f("24h", 1),
            _1w: f("1w", 7),
            _1m: f("1m", 30),
            _3m: f("3m", 3 * 30),
            _6m: f("6m", 6 * 30),
            _1y: f("1y", 365),
            _2y: f("2y", 2 * 365),
            _3y: f("3y", 3 * 365),
            _4y: f("4y", 4 * 365),
            _5y: f("5y", 5 * 365),
            _6y: f("6y", 6 * 365),
            _8y: f("8y", 8 * 365),
            _10y: f("10y", 10 * 365),
        }
    }
}
