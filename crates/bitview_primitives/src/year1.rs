use bitview_error::{Error, Result};
use crate::Timestamp;
use derive_more::Into;
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Date, Day1, Month1};

#[cfg(feature = "storage")]
use vecdb::Pco;

/// Index of a year.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, Into,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[into(u64)]
#[cfg_attr(feature = "storage", derive(Pco))]
pub struct Year1(u8);

crate::impl_integer_index!(Year1, u8);
crate::impl_index!(pub(crate) Year1, "year1");

impl Year1 {
    pub fn to_timestamp(&self) -> Timestamp {
        Timestamp::from(Date::from(*self))
    }
}

impl From<Day1> for Year1 {
    #[inline]
    fn from(value: Day1) -> Self {
        Self::from(usize::from(Date::from(value).year() - 2009))
    }
}

impl TryFrom<Date> for Year1 {
    type Error = Error;

    #[inline]
    fn try_from(value: Date) -> Result<Self> {
        value.try_into_jiff()?;
        let years = value
            .year()
            .checked_sub(2009)
            .ok_or(Error::UnindexableDate)?;
        u8::try_from(years)
            .map(Self)
            .map_err(|_| Error::UnindexableDate)
    }
}

impl From<Month1> for Year1 {
    #[inline]
    fn from(value: Month1) -> Self {
        Self((usize::from(value) / 12) as u8)
    }
}
