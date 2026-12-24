use std::{iter, ops::Range};

use bitview_error::{Error, Result};
use bitview_primitives::Height;
use rayon::{current_num_threads, prelude::*};

use crate::{UrpdCells, UrpdHistory, urpd_history::UrpdTiles};

/// Blocks per parallel segment: long enough that each segment's restore (a checkpoint and its
/// following changes) stays a small share of its work.
const SEGMENT_BLOCKS: usize = 5000;

/// What an owner makes of the cells after each of its blocks: computed in parallel segments, then
/// consumed in block order.
pub trait UrpdConsumer: Sync {
    /// Whether [`Self::compute`] reads the tiles.
    const TILED: bool;
    /// Buffers reused from block to block, one of them from update to update.
    type Scratch: Default + Send;
    /// One segment's cursors.
    type Worker<'w>: Send
    where
        Self: 'w;
    type Output: Send;

    /// The blocks to walk, maybe none.
    fn range(&self) -> Range<usize>;
    fn worker(&self, blocks: Range<usize>) -> Self::Worker<'_>;
    fn compute(
        &self,
        worker: &mut Self::Worker<'_>,
        scratch: &mut Self::Scratch,
        height: Height,
        cells: &UrpdCells,
        tiles: Option<&UrpdTiles>,
    ) -> Self::Output;
    fn consume(&mut self, height: Height, output: Self::Output) -> Result<()>;
    /// After the last block, or without any.
    fn finish(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Computes and keeps one block's output.
type Evaluate<'s> = Box<dyn FnMut(Height, &UrpdCells, Option<&UrpdTiles>) + Send + 's>;

/// A [`UrpdConsumer`] without its types: one walk drives consumers of different ones, at one
/// virtual call per block and consumer.
trait ErasedConsumer {
    fn range(&self) -> Range<usize>;
    fn tiled(&self) -> bool;
    /// This consumer's part of each segment of `window`, where it has one.
    fn begin<'s>(&'s mut self, window: &[Range<usize>]) -> Vec<Option<(Range<usize>, Evaluate<'s>)>>;
    /// Consumes what the window's segments computed.
    fn flush(&mut self) -> Result<()>;
    fn finish(&mut self) -> Result<()>;
}

/// A consumer of [`UrpdWalk`], ready to share it with others.
pub struct UrpdWalkConsumer<'a>(Box<dyn ErasedConsumer + 'a>);

impl<'a> UrpdWalkConsumer<'a> {
    /// `scratch` is the one kept across updates.
    pub fn new<C: UrpdConsumer + 'a>(consumer: C, scratch: &'a mut C::Scratch) -> Self {
        Self(Box::new(Buffered {
            consumer,
            kept_scratch: scratch,
            extra_scratch: Vec::new(),
            outputs: Vec::new(),
        }))
    }

    pub fn range(&self) -> Range<usize> {
        self.0.range()
    }
}

/// A consumer with a scratch and the outputs of each of a window's segments.
struct Buffered<'a, C: UrpdConsumer> {
    consumer: C,
    kept_scratch: &'a mut C::Scratch,
    extra_scratch: Vec<C::Scratch>,
    outputs: Vec<(Range<usize>, Vec<C::Output>)>,
}

impl<C: UrpdConsumer> ErasedConsumer for Buffered<'_, C> {
    fn range(&self) -> Range<usize> {
        self.consumer.range()
    }

    fn tiled(&self) -> bool {
        C::TILED
    }

    fn begin<'s>(&'s mut self, window: &[Range<usize>]) -> Vec<Option<(Range<usize>, Evaluate<'s>)>> {
        self.outputs.resize_with(window.len(), Default::default);
        self.extra_scratch.resize_with(window.len() - 1, Default::default);
        let consumer = &self.consumer;
        let range = consumer.range();
        iter::once(&mut *self.kept_scratch)
            .chain(&mut self.extra_scratch)
            .zip(&mut self.outputs)
            .zip(window)
            .map(|((scratch, (blocks, outputs)), segment)| {
                let part = intersect(segment, &range);
                *blocks = part.clone();
                if part.is_empty() {
                    return None;
                }
                outputs.reserve(part.len());
                let mut worker = consumer.worker(part.clone());
                let evaluate: Evaluate<'s> = Box::new(move |height, cells, tiles| {
                    outputs.push(consumer.compute(&mut worker, scratch, height, cells, tiles));
                });
                Some((part, evaluate))
            })
            .collect()
    }

    fn flush(&mut self) -> Result<()> {
        for (blocks, outputs) in &mut self.outputs {
            debug_assert_eq!(outputs.len(), blocks.len());
            for (height, output) in blocks.clone().zip(outputs.drain(..)) {
                self.consumer.consume(Height::from(height), output)?;
            }
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        self.consumer.finish()
    }
}

struct WalkState {
    end: usize,
    cells: UrpdCells,
    tiles: Option<UrpdTiles>,
}

/// A walk over the URPD history shared across one or more [`UrpdWalkConsumer`]s. The cells (and
/// tiles when needed) after a complete walk are kept, and the next walk resumes from them when its
/// first segment starts where they end on the same chain.
#[derive(Default)]
pub struct UrpdWalk {
    last: Option<WalkState>,
}

impl UrpdWalk {
    /// Walks every consumer's blocks at once, then finishes each.
    pub fn run(
        &mut self,
        history: &UrpdHistory,
        consumers: &mut [UrpdWalkConsumer<'_>],
    ) -> Result<()> {
        let ranges = consumers.iter().map(UrpdWalkConsumer::range).filter(|range| !range.is_empty());
        if let Some(blocks) = ranges.reduce(|a, b| a.start.min(b.start)..a.end.max(b.end)) {
            self.walk(blocks, history, consumers)?;
        }
        consumers.iter_mut().try_for_each(|consumer| consumer.0.finish())
    }

    /// Restores each segment's cells once for all its consumers, and tiles only where one reads
    /// them. Segments run in parallel windows of `current_num_threads()`, the first from the kept
    /// cells when they follow the chain; each window's outputs are consumed before the next.
    fn walk(
        &mut self,
        blocks: Range<usize>,
        history: &UrpdHistory,
        consumers: &mut [UrpdWalkConsumer<'_>],
    ) -> Result<()> {
        if blocks.end > history.len() {
            return Err(Error::Internal("URPD history short of the walk"));
        }
        let mut kept = match self.last.take() {
            Some(state)
                if state.end == blocks.start && history.follows(&state.cells, state.end)? =>
            {
                Some(state)
            }
            _ => None,
        };
        for window in split_segments(blocks.clone()).chunks(current_num_threads()) {
            let mut segments: Vec<_> = window
                .iter()
                .map(|blocks| Segment {
                    blocks: blocks.clone(),
                    kept: kept.take(),
                    tiled: false,
                    consumers: Vec::new(),
                })
                .collect();
            for consumer in consumers.iter_mut() {
                let tiled = consumer.0.tiled();
                for (segment, part) in segments.iter_mut().zip(consumer.0.begin(window)) {
                    segment.tiled |= tiled && part.is_some();
                    segment.consumers.extend(part);
                }
            }
            let states = segments
                .into_par_iter()
                .map(|segment| segment.run(blocks.end, history))
                .collect::<Result<Vec<_>>>()?;
            for consumer in consumers.iter_mut() {
                consumer.0.flush()?;
            }
            self.last = states.into_iter().flatten().next_back();
        }
        Ok(())
    }
}

struct Segment<'s> {
    blocks: Range<usize>,
    kept: Option<WalkState>,
    tiled: bool,
    consumers: Vec<(Range<usize>, Evaluate<'s>)>,
}

impl Segment<'_> {
    /// Returns where it stands when it ends the walk.
    fn run(self, walk_end: usize, history: &UrpdHistory) -> Result<Option<WalkState>> {
        let Self {
            blocks,
            kept,
            tiled,
            mut consumers,
        } = self;
        if consumers.is_empty() {
            return Ok(None);
        }
        let (mut cells, tiles) = match kept {
            Some(state) => (state.cells, state.tiles),
            None => (history.at(blocks.start, walk_end)?, None),
        };
        let mut tiles = tiled.then(|| tiles.unwrap_or_else(|| UrpdTiles::from_cells(&cells)));
        let ends_walk = blocks.end == walk_end;
        history.walk(blocks, &mut cells, tiles.as_mut(), |height, cells, tiles| {
            for (range, evaluate) in &mut consumers {
                if range.contains(&usize::from(height)) {
                    evaluate(height, cells, tiles);
                }
            }
        })?;
        Ok(ends_walk.then_some(WalkState {
            end: walk_end,
            cells,
            tiles,
        }))
    }
}

fn intersect(a: &Range<usize>, b: &Range<usize>) -> Range<usize> {
    let start = a.start.max(b.start);
    let end = a.end.min(b.end);
    if start < end { start..end } else { 0..0 }
}

fn split_segments(range: Range<usize>) -> Vec<Range<usize>> {
    if range.len() <= SEGMENT_BLOCKS {
        return vec![range];
    }
    let mut segments = Vec::new();
    let mut start = range.start;
    while start < range.end {
        let end = ((start / SEGMENT_BLOCKS + 1) * SEGMENT_BLOCKS).min(range.end);
        segments.push(start..end);
        start = end;
    }
    segments
}
