use std::{iter, marker::PhantomData, ops::Range};

use brk_error::{Error, Result};
use brk_types::Height;
use rayon::{current_num_threads, prelude::*};

use crate::{UrpdCells, UrpdHistory, urpd_history::UrpdTiles};

/// Blocks per parallel segment: long enough that each segment's restore (a checkpoint and its
/// following changes) stays a small share of its work.
const SEGMENT_BLOCKS: usize = 5000;

struct WalkState {
    end: usize,
    cells: UrpdCells,
    tiles: Option<UrpdTiles>,
}

// Type-erased per-segment worker so one `UrpdWalk::run` slice drives heterogeneous consumers
// together (one virtual call per block per consumer, noise next to per-block URPD evaluation).
trait UrpdSegment: Send {
    fn compute(
        &mut self,
        height: Height,
        cells: &UrpdCells,
        tiles: Option<&UrpdTiles>,
    ) -> Result<()>;
}

type SegmentConsumer<'s> = (Range<usize>, Box<dyn UrpdSegment + 's>);

trait WalkConsumer {
    fn range(&self) -> Range<usize>;
    fn needs_tiles(&self) -> bool;
    fn begin_window<'s>(
        &'s mut self,
        ranges: &[Range<usize>],
    ) -> Vec<Option<Box<dyn UrpdSegment + 's>>>;
    fn flush_segment(&mut self, slot: usize, range: Range<usize>) -> Result<()>;
    fn finish(&mut self) -> Result<()>;
}

/// A type-erased consumer of [`UrpdWalk`], constructed via [`urpd_consumer`] or
/// [`crate::cost_basis_consumer`]. Uses dynamic dispatch so callers can pass a heterogeneous
/// `&mut [UrpdWalkConsumer]` slice into one shared walk.
pub struct UrpdWalkConsumer<'a>(Box<dyn WalkConsumer + 'a>);

impl UrpdWalkConsumer<'_> {
    /// The block range this consumer needs walked. An empty range skips the walk.
    pub fn range(&self) -> Range<usize> {
        self.0.range()
    }
}

/// Adapts `worker`, `compute`, `consume`, and `finish` closures into an untiled
/// [`UrpdWalkConsumer`] with per-window output buffering and kept-scratch reuse across tip
/// updates.
pub fn urpd_consumer<'a, S, T, W, R>(
    range: Range<usize>,
    scratch: &'a mut S,
    state: T,
    worker: impl Fn(Range<usize>) -> W + Sync + 'a,
    compute: impl Fn(&mut W, &mut S, Height, &UrpdCells) -> Result<R> + Sync + 'a,
    consume: impl FnMut(&mut T, Height, R) -> Result<()> + 'a,
    finish: impl FnMut(&mut T) -> Result<()> + 'a,
) -> UrpdWalkConsumer<'a>
where
    S: Default + Send + 'a,
    T: 'a,
    W: Send + 'a,
    R: Send + 'a,
{
    make_consumer::<false, _, _, _, _>(
        range,
        scratch,
        state,
        worker,
        move |worker: &mut W,
              scratch: &mut S,
              height: Height,
              cells: &UrpdCells,
              _: Option<&UrpdTiles>| {
            compute(worker, scratch, height, cells)
        },
        consume,
        finish,
    )
}

pub(crate) fn tiled_consumer<'a, S, T, W, R>(
    range: Range<usize>,
    scratch: &'a mut S,
    state: T,
    worker: impl Fn(Range<usize>) -> W + Sync + 'a,
    compute: impl Fn(&mut W, &mut S, Height, &UrpdCells, &UrpdTiles) -> Result<R> + Sync + 'a,
    consume: impl FnMut(&mut T, Height, R) -> Result<()> + 'a,
    finish: impl FnMut(&mut T) -> Result<()> + 'a,
) -> UrpdWalkConsumer<'a>
where
    S: Default + Send + 'a,
    T: 'a,
    W: Send + 'a,
    R: Send + 'a,
{
    make_consumer::<true, _, _, _, _>(
        range,
        scratch,
        state,
        worker,
        move |worker: &mut W,
              scratch: &mut S,
              height: Height,
              cells: &UrpdCells,
              tiles: Option<&UrpdTiles>| {
            compute(
                worker,
                scratch,
                height,
                cells,
                tiles.expect("tiled consumer requires tiles"),
            )
        },
        consume,
        finish,
    )
}

fn make_consumer<'a, const TILED: bool, S, T, W, R>(
    range: Range<usize>,
    scratch: &'a mut S,
    state: T,
    worker: impl Fn(Range<usize>) -> W + Sync + 'a,
    compute: impl Fn(&mut W, &mut S, Height, &UrpdCells, Option<&UrpdTiles>) -> Result<R>
    + Sync
    + 'a,
    consume: impl FnMut(&mut T, Height, R) -> Result<()> + 'a,
    finish: impl FnMut(&mut T) -> Result<()> + 'a,
) -> UrpdWalkConsumer<'a>
where
    S: Default + Send + 'a,
    T: 'a,
    W: Send + 'a,
    R: Send + 'a,
{
    UrpdWalkConsumer(Box::new(FnConsumer::<TILED, _, _, _, _, _, _, _, _> {
        range,
        kept_scratch: scratch,
        extra_scratch: Vec::new(),
        outputs: Vec::new(),
        state,
        worker,
        compute,
        consume,
        finish,
        _worker: PhantomData,
    }))
}

struct FnConsumer<'a, const TILED: bool, S, T, W, R, FW, FC, FCon, FFin> {
    range: Range<usize>,
    kept_scratch: &'a mut S,
    extra_scratch: Vec<S>,
    outputs: Vec<Vec<R>>,
    state: T,
    worker: FW,
    compute: FC,
    consume: FCon,
    finish: FFin,
    _worker: PhantomData<fn() -> W>,
}

impl<const TILED: bool, S, T, W, R, FW, FC, FCon, FFin> WalkConsumer
    for FnConsumer<'_, TILED, S, T, W, R, FW, FC, FCon, FFin>
where
    S: Default + Send,
    W: Send,
    R: Send,
    FW: Fn(Range<usize>) -> W + Sync,
    FC: Fn(&mut W, &mut S, Height, &UrpdCells, Option<&UrpdTiles>) -> Result<R> + Sync,
    FCon: FnMut(&mut T, Height, R) -> Result<()>,
    FFin: FnMut(&mut T) -> Result<()>,
{
    fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    fn needs_tiles(&self) -> bool {
        TILED
    }

    fn begin_window<'s>(
        &'s mut self,
        ranges: &[Range<usize>],
    ) -> Vec<Option<Box<dyn UrpdSegment + 's>>> {
        self.outputs.resize_with(ranges.len(), Vec::new);
        self.extra_scratch
            .resize_with(ranges.len().saturating_sub(1), S::default);

        let worker = &self.worker;
        let compute = &self.compute;
        let scratches = iter::once(&mut *self.kept_scratch).chain(self.extra_scratch.iter_mut());

        ranges
            .iter()
            .zip(&mut self.outputs)
            .zip(scratches)
            .map(|((range, output), scratch)| {
                output.clear();
                if range.is_empty() {
                    return None;
                }
                output.reserve(range.len());
                Some(Box::new(FnSegment {
                    worker: worker(range.clone()),
                    scratch,
                    compute,
                    output,
                }) as Box<dyn UrpdSegment + 's>)
            })
            .collect()
    }

    fn flush_segment(&mut self, slot: usize, range: Range<usize>) -> Result<()> {
        let output = &mut self.outputs[slot];
        debug_assert_eq!(output.len(), range.len());
        for (height, item) in range.zip(output.drain(..)) {
            (self.consume)(&mut self.state, Height::from(height), item)?;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        (self.finish)(&mut self.state)
    }
}

struct FnSegment<'s, S, W, R, FC> {
    worker: W,
    scratch: &'s mut S,
    compute: &'s FC,
    output: &'s mut Vec<R>,
}

impl<S, W, R, FC> UrpdSegment for FnSegment<'_, S, W, R, FC>
where
    S: Send,
    W: Send,
    R: Send,
    FC: Fn(&mut W, &mut S, Height, &UrpdCells, Option<&UrpdTiles>) -> Result<R> + Sync,
{
    fn compute(
        &mut self,
        height: Height,
        cells: &UrpdCells,
        tiles: Option<&UrpdTiles>,
    ) -> Result<()> {
        self.output.push((self.compute)(
            &mut self.worker,
            self.scratch,
            height,
            cells,
            tiles,
        )?);
        Ok(())
    }
}

/// A walk over the URPD history shared across one or more [`UrpdWalkConsumer`]s. The cells (and
/// tiles when needed) after a complete walk are kept, and the next walk resumes from them when its
/// first segment starts where they end on the same chain.
#[derive(Default)]
pub struct UrpdWalk {
    last: Option<WalkState>,
}

impl UrpdWalk {
    /// Walks the union of every non-empty consumer's range once, restoring each segment's cells
    /// (and tiles only on segments with a tiled consumer) once across all active consumers. A
    /// single-segment range runs inline from the kept cells when they follow the chain; a longer
    /// range walks `SEGMENT_BLOCKS`-aligned segments in parallel windows of
    /// `current_num_threads()`, reusing the kept cells on segment 0 when they match, and flushes
    /// every consumer in block order before finishing each.
    pub fn run(
        &mut self,
        history: &UrpdHistory,
        consumers: &mut [UrpdWalkConsumer<'_>],
    ) -> Result<()> {
        let mut kept = self.last.take();
        let mut start = usize::MAX;
        let mut end = 0;
        let mut ranges = Vec::with_capacity(consumers.len());
        let mut needs_tiles = Vec::with_capacity(consumers.len());
        for consumer in consumers.iter() {
            let range = consumer.0.range();
            if range.end > history.len() {
                return Err(Error::Internal("URPD history short of the walk"));
            }
            if !range.is_empty() {
                start = start.min(range.start);
                end = end.max(range.end);
            }
            ranges.push(range);
            needs_tiles.push(consumer.0.needs_tiles());
        }
        if start >= end {
            self.last = kept;
            for consumer in consumers.iter_mut() {
                consumer.0.finish()?;
            }
            return Ok(());
        }

        let segments = split_segments(start..end);
        let mut first_state = match kept.take() {
            Some(state) if state.end == start && history.follows(&state.cells, state.end)? => {
                Some(state)
            }
            _ => None,
        };

        let mut last = None;
        for window in segments.chunks(current_num_threads()) {
            let states = {
                let mut per_segment: Vec<Vec<SegmentConsumer<'_>>> =
                    (0..window.len()).map(|_| Vec::new()).collect();
                let mut seg_tiled = vec![false; window.len()];
                for (ci, consumer) in consumers.iter_mut().enumerate() {
                    let active: Vec<Range<usize>> = window
                        .iter()
                        .map(|seg| intersect(seg, &ranges[ci]))
                        .collect();
                    if active.iter().all(Range::is_empty) {
                        continue;
                    }
                    let tiled = needs_tiles[ci];
                    let segs = consumer.0.begin_window(&active);
                    for (slot, (range, seg)) in active.into_iter().zip(segs).enumerate() {
                        if let Some(seg) = seg {
                            debug_assert!(!range.is_empty());
                            seg_tiled[slot] |= tiled;
                            per_segment[slot].push((range, seg));
                        }
                    }
                }
                let first = first_state.take();
                if window.len() == 1 {
                    let state = run_segment(
                        window[0].clone(),
                        end,
                        seg_tiled[0],
                        history,
                        first,
                        &mut per_segment[0],
                    )?;
                    vec![state]
                } else {
                    let mut initial: Vec<Option<WalkState>> =
                        (0..window.len()).map(|_| None).collect();
                    initial[0] = first;
                    window
                        .par_iter()
                        .zip(initial)
                        .zip(seg_tiled.par_iter())
                        .zip(per_segment.par_iter_mut())
                        .map(|(((segment, reused), &tiled), segs)| {
                            run_segment(segment.clone(), end, tiled, history, reused, segs)
                        })
                        .collect::<Result<Vec<_>>>()?
                }
            };
            for (slot, (segment, state)) in window.iter().zip(states).enumerate() {
                for (ci, consumer) in consumers.iter_mut().enumerate() {
                    let active = intersect(segment, &ranges[ci]);
                    if !active.is_empty() {
                        consumer.0.flush_segment(slot, active)?;
                    }
                }
                last = state.or(last);
            }
        }
        for consumer in consumers.iter_mut() {
            consumer.0.finish()?;
        }
        self.last = last;
        Ok(())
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

fn run_segment(
    segment: Range<usize>,
    walk_end: usize,
    tiled: bool,
    history: &UrpdHistory,
    reused: Option<WalkState>,
    consumers: &mut [SegmentConsumer<'_>],
) -> Result<Option<WalkState>> {
    if consumers.is_empty() {
        return Ok(None);
    }
    let (mut cells, mut tiles) = match reused {
        Some(state) => {
            let tiles = if tiled {
                state
                    .tiles
                    .unwrap_or_else(|| UrpdTiles::from_cells(&state.cells))
            } else {
                UrpdTiles::default()
            };
            (state.cells, tiles)
        }
        None => {
            let cells = history.at(segment.start, walk_end)?;
            let tiles = if tiled {
                UrpdTiles::from_cells(&cells)
            } else {
                UrpdTiles::default()
            };
            (cells, tiles)
        }
    };
    if tiled {
        walk_segment::<true>(segment.clone(), history, &mut cells, &mut tiles, consumers)?;
    } else {
        walk_segment::<false>(segment.clone(), history, &mut cells, &mut tiles, consumers)?;
    }
    Ok((segment.end == walk_end).then_some(WalkState {
        end: walk_end,
        cells,
        tiles: tiled.then_some(tiles),
    }))
}

fn walk_segment<const TILED: bool>(
    segment: Range<usize>,
    history: &UrpdHistory,
    cells: &mut UrpdCells,
    tiles: &mut UrpdTiles,
    consumers: &mut [SegmentConsumer<'_>],
) -> Result<()> {
    history.walk::<TILED>(segment, cells, tiles, |height, cells, tiles| {
        let tiles = TILED.then_some(tiles);
        let h = usize::from(height);
        for (active, consumer) in consumers.iter_mut() {
            if active.contains(&h) {
                consumer.compute(height, cells, tiles)?;
            }
        }
        Ok(())
    })
}
