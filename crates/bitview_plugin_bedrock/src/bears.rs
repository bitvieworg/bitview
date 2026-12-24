use bitview_traversable::Traversable;

/// One per bear market, by the year its visit to the rock began in: a new one is a line here, in
/// [`BearId`] and in [`BearId::year`], a new `opens`, and its sentence among the plugin's `also`.
#[derive(Clone, Copy, Default, Traversable)]
#[traversable(choice = "Which bear market", opens = _2026)]
pub struct Bears<T> {
    #[traversable(lead = "2018.", choice = "2018")]
    pub _2018: T,
    #[traversable(lead = "2022.", choice = "2022")]
    pub _2022: T,
    #[traversable(lead = "2026.", choice = "2026")]
    pub _2026: T,
}

collection!(BearId for Bears {
    Of2018 => _2018,
    Of2022 => _2022,
    Of2026 => _2026,
});

impl BearId {
    pub const fn year(self) -> u16 {
        match self {
            Self::Of2018 => 2018,
            Self::Of2022 => 2022,
            Self::Of2026 => 2026,
        }
    }
}
