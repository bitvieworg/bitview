use std::{ops::Range, sync::Arc};

use bitview_primitives::{Height, ONE_DAY_IN_SEC, Timestamp, Version};
use rangeindex::Pages;
use vecdb::{
    AnyVec, ReadOnlyClone, ReadableBoxedVec, ReadableCloneableVec, ReadableVec, TypedVec,
};

use crate::{BlockTimes, shapes::Windows};

pub type WindowStarts<'a> = Windows<&'a LazyWindowStartVec>;

/// The first block inside each block's trailing window, searched in the resident block times:
/// `timestamps` gives the version and the length readers see.
#[derive(Clone)]
pub struct LazyWindowStartVec {
    name: Arc<str>,
    version: Version,
    duration_seconds: u32,
    timestamps: ReadableBoxedVec<Height, Timestamp>,
    times: BlockTimes,
}

impl LazyWindowStartVec {
    pub fn days(
        name: &str,
        version: Version,
        days: u32,
        timestamps: &(impl ReadableCloneableVec<Height, Timestamp> + ?Sized),
        times: &BlockTimes,
    ) -> Self {
        // A window holds at least its own height: its start is never past it.
        debug_assert!(days > 0, "{name}: a window spans at least one day");
        Self {
            name: Arc::from(name),
            version,
            duration_seconds: days * ONE_DAY_IN_SEC,
            timestamps: timestamps.read_only_boxed_clone(),
            times: times.clone(),
        }
    }

    /// The first of `blocks` inside the window that ends at `time`.
    fn start(&self, times: &Pages<Timestamp>, blocks: Range<usize>, time: Timestamp) -> usize {
        times.partition_point_in(blocks, |&older| *time - *older >= self.duration_seconds)
    }

    /// The window starts of ascending `blocks`, up to the first one without a time.
    fn read_starts(&self, blocks: impl IntoIterator<Item = usize>, out: &mut Vec<Height>) {
        let times = self.times.load();
        // Starts never decrease: each is searched from the one before it.
        let mut start = 0;
        for block in blocks {
            let Some(&time) = times.get(block) else {
                break;
            };
            start = self.start(&times, start..block, time);
            out.push(Height::from(start));
        }
    }
}

impl AnyVec for LazyWindowStartVec {
    fn version(&self) -> Version {
        self.version + self.timestamps.version()
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn len(&self) -> usize {
        self.timestamps.len()
    }

    fn is_mutable(&self) -> bool {
        self.timestamps.is_mutable()
    }

    vecdb::any_vec_type_methods!(Height, Height);
}

impl TypedVec for LazyWindowStartVec {
    type I = Height;
    type T = Height;
}

impl ReadableVec<Height, Height> for LazyWindowStartVec {
    fn read_into_at(&self, from: usize, to: usize, buf: &mut Vec<Height>) {
        let to = to.min(self.visible_len());
        buf.reserve(to.saturating_sub(from));
        self.read_starts(from..to, buf);
    }

    fn collect_one_at(&self, index: usize) -> Option<Height> {
        if index >= self.visible_len() {
            return None;
        }
        let times = self.times.load();
        let &time = times.get(index)?;
        Some(Height::from(self.start(&times, 0..index, time)))
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<Height>) {
        let len = self.visible_len();
        let indices = &indices[..indices.partition_point(|&index| index < len)];
        out.reserve(indices.len());
        self.read_starts(indices.iter().copied(), out);
    }
}

impl ReadOnlyClone for LazyWindowStartVec {
    type ReadOnly = Self;

    fn read_only_clone(&self) -> Self {
        self.clone()
    }
}

bitview_traversable::leaf!([] LazyWindowStartVec);
