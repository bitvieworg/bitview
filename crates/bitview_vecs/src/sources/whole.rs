//! Works out the values only a period's blocks taken together give: its different addresses, its
//! median fee.

use std::{mem, ops::Range};

use bitview_compute::{prepare_computed, write_locked};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Height, Version};
use bitview_traversable::Whole;
use rayon::prelude::*;
use vecdb::{AnyStoredVec, AnyVec, PcoVecValue, VecIndex};

use crate::{PeriodVec, RangeMapVec};

/// Closed periods worked out side by side between two writes: what a stop waits for, and loses.
const WAVE: usize = 128;

/// What a period's blocks are gathered into: the addresses seen, a count of each fee.
pub trait Gather: Default + Send {
    type Value;

    /// Back to nothing gathered, keeping the memory.
    fn clear(&mut self);

    fn value(&self) -> Self::Value;
}

/// The blocks of the open period, gathered, kept from one update to the next.
#[derive(Default)]
pub struct Open<G> {
    gathered: G,
    blocks: Range<usize>,
}

impl<G: Gather> Open<G> {
    /// Gathers the period's blocks from `start` to `end`, the ones before `changed` being those of
    /// the last update. What is held serves when it is exactly those; a new period, a restart, a
    /// reorg and several periods at once all fail that one check, and it starts over.
    fn reach(
        &mut self,
        start: usize,
        changed: usize,
        end: usize,
        read: impl Fn(&mut G, Range<usize>) -> Result<()>,
    ) -> Result<G::Value> {
        let mut next = changed;
        // Taken, so that a read that fails leaves nothing that looks whole.
        if mem::take(&mut self.blocks) != (start..changed) {
            self.gathered.clear();
            next = start;
        }
        read(&mut self.gathered, next..end)?;
        self.blocks = start..end;
        Ok(self.gathered.value())
    }
}

/// Appends each period's value to `outputs`, from the first period `blocks` (those new or changed
/// in this update, up to the tip) reach: `read` gathers a range of one period's blocks. A closed
/// period is worked out once, from its first block, several side by side; the last one is `open`.
pub fn compute_whole<I, T, G, const N: usize>(
    mut outputs: [&mut PeriodVec<I, T, Whole>; N],
    open: &mut Open<G>,
    version: Version,
    first_height: &RangeMapVec<I, Height>,
    blocks: Range<usize>,
    read: impl Fn(&mut G, Range<usize>) -> Result<()> + Sync,
    exit: &Exit,
) -> Result<()>
where
    I: VecIndex,
    T: PcoVecValue,
    G: Gather<Value = [T; N]>,
{
    let Range { start: changed, end } = blocks;
    let periods = first_height.load();
    let Some(last) = periods.reached(end).checked_sub(1) else {
        return Ok(());
    };
    // The period of the last unchanged block: a replaced block can have been in it.
    let first = prepare_computed(
        outputs.each_mut().map(|output| &mut **output),
        version + first_height.version(),
        periods.reached(changed).saturating_sub(1),
        exit,
    )?;
    for wave in (first..last).step_by(WAVE) {
        let closed = (wave..last.min(wave + WAVE))
            .into_par_iter()
            .map_init(G::default, |gathered, period| {
                gathered.clear();
                read(gathered, periods.range(period, end))?;
                Ok(gathered.value())
            })
            .collect::<Result<Vec<_>>>()?;
        for values in closed {
            for (output, value) in outputs.iter_mut().zip(values) {
                output.push_period(value, false);
            }
        }
        write_locked(
            outputs.iter_mut().map(|output| &mut **output as &mut dyn AnyStoredVec),
            exit,
        )?;
        exit.check()?;
    }
    let start = periods.range(last, end).start;
    for (output, value) in outputs.iter_mut().zip(open.reach(start, changed, end, read)?) {
        output.push_period(value, true);
    }
    Ok(())
}
