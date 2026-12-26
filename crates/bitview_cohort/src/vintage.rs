use bitview_primitives::Date;
#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use bitview_primitives::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::CohortId;

cohort_table! {
    #[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
    #[cfg_attr(feature = "storage", derive(Traversable))]
    pub struct Vintage<T> as VintageId;
    choice bitview_primitives::choices::YEAR, opens _2009;
    names VINTAGE_NAMES;

    _2009 => _2009 = "vintage_2009" ("2009", "Vintage 2009", "2009."),
    _2010 => _2010 = "vintage_2010" ("2010", "Vintage 2010", "2010."),
    _2011 => _2011 = "vintage_2011" ("2011", "Vintage 2011", "2011."),
    _2012 => _2012 = "vintage_2012" ("2012", "Vintage 2012", "2012."),
    _2013 => _2013 = "vintage_2013" ("2013", "Vintage 2013", "2013."),
    _2014 => _2014 = "vintage_2014" ("2014", "Vintage 2014", "2014."),
    _2015 => _2015 = "vintage_2015" ("2015", "Vintage 2015", "2015."),
    _2016 => _2016 = "vintage_2016" ("2016", "Vintage 2016", "2016."),
    _2017 => _2017 = "vintage_2017" ("2017", "Vintage 2017", "2017."),
    _2018 => _2018 = "vintage_2018" ("2018", "Vintage 2018", "2018."),
    _2019 => _2019 = "vintage_2019" ("2019", "Vintage 2019", "2019."),
    _2020 => _2020 = "vintage_2020" ("2020", "Vintage 2020", "2020."),
    _2021 => _2021 = "vintage_2021" ("2021", "Vintage 2021", "2021."),
    _2022 => _2022 = "vintage_2022" ("2022", "Vintage 2022", "2022."),
    _2023 => _2023 = "vintage_2023" ("2023", "Vintage 2023", "2023."),
    _2024 => _2024 = "vintage_2024" ("2024", "Vintage 2024", "2024."),
    _2025 => _2025 = "vintage_2025" ("2025", "Vintage 2025", "2025."),
    _2026 => _2026 = "vintage_2026" ("2026", "Vintage 2026", "2026."),
    _2027 => _2027 = "vintage_2027" ("2027", "Vintage 2027", "2027."),
    _2028 => _2028 = "vintage_2028" ("2028", "Vintage 2028", "2028."),
}

impl<T> Vintage<T> {
    /// The cohort of coins created at `timestamp`; none past the last listed year (see
    /// [`VintageId::LAST_YEAR`]).
    pub fn get_mut(&mut self, timestamp: Timestamp) -> Option<&mut T> {
        let year = Date::from(timestamp).year();
        year.checked_sub(2009)
            .and_then(|offset| VintageId::ALL.get(usize::from(offset)))
            .map(|id| id.select_mut(self))
    }
}

impl VintageId {
    /// The last year listed. The list runs a year ahead: a block in this year means the next
    /// year's cohort must be added before it begins (see [`creation_cohorts_ahead`]).
    pub const LAST_YEAR: u16 = Self::FIRST_YEAR + Self::ALL.len() as u16 - 1;
    pub const FIRST_YEAR: u16 = 2009;

    pub const fn cohort(self) -> CohortId {
        CohortId::Vintage(self)
    }
}
