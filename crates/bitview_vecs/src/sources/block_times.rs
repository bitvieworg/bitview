use std::sync::Arc;

use arc_swap::{ArcSwap, Guard};
use bitview_primitives::{Height, Timestamp};
use rangeindex::Pages;
use vecdb::{ReadableVec, VecIndex};

/// Every block's monotonic time in memory, four bytes a block: a search among them costs no read.
/// Clones share them; their writer calls [`Self::update`].
#[derive(Clone, Default)]
pub struct BlockTimes(Arc<ArcSwap<Pages<Timestamp>>>);

impl BlockTimes {
    /// Takes in the monotonic `timestamps`, changed from `starting_height`.
    pub fn update(
        &self,
        timestamps: &impl ReadableVec<Height, Timestamp>,
        starting_height: Height,
    ) {
        let mut times = Pages::clone(&self.load());
        times.truncate(starting_height.to_usize());
        timestamps.for_each_chunk_at(times.len(), timestamps.len(), &mut |_, chunk| {
            times.extend_from_slice(chunk);
        });
        self.0.store(Arc::new(times));
    }

    /// The latest published times; load them once per read.
    #[inline]
    pub(crate) fn load(&self) -> Guard<Arc<Pages<Timestamp>>> {
        self.0.load()
    }
}
