use bitview_traversable::Traversable;

#[derive(Clone, Traversable)]
pub struct Levels<T> {
    #[traversable(lead = "10%.")]
    pub p10: T,
    #[traversable(lead = "20%.")]
    pub p20: T,
    #[traversable(lead = "30%.")]
    pub p30: T,
    #[traversable(lead = "40%.")]
    pub p40: T,
    #[traversable(lead = "50%.")]
    pub median: T,
    #[traversable(lead = "60%.")]
    pub p60: T,
    #[traversable(lead = "70%.")]
    pub p70: T,
    #[traversable(lead = "80%.")]
    pub p80: T,
    #[traversable(lead = "90%.")]
    pub p90: T,
}

collection!(LevelId for Levels {
    P10 => p10,
    P20 => p20,
    P30 => p30,
    P40 => p40,
    Median => median,
    P60 => p60,
    P70 => p70,
    P80 => p80,
    P90 => p90,
});
