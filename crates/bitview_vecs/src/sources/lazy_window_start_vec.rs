use std::sync::Arc;

use bitview_primitives::{Height, ONE_DAY_IN_SEC, Timestamp, Version};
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

    /// The window starts of ascending `blocks`, up to the first one without a time.
    fn try_for_each_start<E>(
        &self,
        blocks: impl IntoIterator<Item = usize>,
        mut each: impl FnMut(Height) -> Result<(), E>,
    ) -> Result<(), E> {
        let times = self.times.load();
        // Starts never decrease: each is searched from the one before it.
        let mut start = 0;
        for block in blocks {
            let Some(&time) = times.get(block) else {
                break;
            };
            start = times.partition_point_in(start..block, |&older| {
                *time - *older >= self.duration_seconds
            });
            each(Height::from(start))?;
        }
        Ok(())
    }

    fn try_for_each_value<E>(
        &self,
        from: usize,
        to: usize,
        each: impl FnMut(Height) -> Result<(), E>,
    ) -> Result<(), E> {
        self.try_for_each_start(from..to.min(self.visible_len()), each)
    }

    fn for_each_value(&self, from: usize, to: usize, mut each: impl FnMut(Height)) {
        let Ok(()) = self.try_for_each_value(from, to, |value| {
            each(value);
            Ok::<_, !>(())
        });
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
    vecdb::visitor_read_methods!(Height, for_each_value, try_for_each_value);

    fn collect_one_at(&self, index: usize) -> Option<Height> {
        let mut start = None;
        self.for_each_value(index, index + 1, |value| start = Some(value));
        start
    }

    fn read_sorted_into_at(&self, indices: &[usize], out: &mut Vec<Height>) {
        let len = self.visible_len();
        let indices = &indices[..indices.partition_point(|&index| index < len)];
        out.reserve(indices.len());
        let Ok(()) = self.try_for_each_start(indices.iter().copied(), |start| {
            out.push(start);
            Ok::<_, !>(())
        });
    }
}

impl ReadOnlyClone for LazyWindowStartVec {
    type ReadOnly = Self;

    fn read_only_clone(&self) -> Self {
        self.clone()
    }
}

bitview_traversable::leaf!([] LazyWindowStartVec);
