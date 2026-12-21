use crate::Height;
use derive_more::Into;
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::FromCoarserIndex;

#[cfg(feature = "storage")]
use vecdb::Pco;

/// Index of a difficulty epoch on the active chain.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, Into,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[into(f64)]
#[cfg_attr(feature = "storage", derive(Pco))]
pub struct DifficultyEpoch(u16);

crate::impl_integer_index!(DifficultyEpoch, u16);
crate::impl_index!(pub(crate) DifficultyEpoch, "difficulty_epoch");

impl From<Height> for DifficultyEpoch {
    #[inline]
    fn from(value: Height) -> Self {
        let epoch = u32::from(value) / crate::chain().difficulty_interval;
        Self(u16::try_from(epoch).expect("Block height exceeds 65,536 difficulty epochs"))
    }
}

impl From<f64> for DifficultyEpoch {
    #[inline]
    fn from(value: f64) -> Self {
        Self(value.round() as u16)
    }
}

impl FromCoarserIndex<DifficultyEpoch> for Height {
    fn max_from_unbounded(coarser: DifficultyEpoch) -> usize {
        (usize::from(coarser) + 1) * crate::chain().difficulty_interval as usize - 1
    }
}
