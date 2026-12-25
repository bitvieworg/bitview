use std::ops::Add;

use bitview_primitives::{Height, Version};
use vecdb::{ReadableBoxedVec, ReadableCloneableVec, VecValue};

use crate::LazyIndexedVec;

/// Each band's values with those of every band above it, added when read: what is at the band's
/// floor or higher. `bands` go from the lowest up, and so do the sums.
pub fn sums_from_top<T, const N: usize>(
    name: &str,
    version: Version,
    bands: [ReadableBoxedVec<Height, T>; N],
) -> [ReadableBoxedVec<Height, T>; N]
where
    T: VecValue + Add<Output = T>,
{
    let mut sums = bands;
    for at in (1..N).rev() {
        let sum = LazyIndexedVec::new(name, version, &sums[at - 1], &sums[at], |_, band, above| {
            band + above
        });
        sums[at - 1] = sum.read_only_boxed_clone();
    }
    sums
}
