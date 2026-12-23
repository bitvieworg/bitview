//! A day's own counts: the different addresses its blocks paid and spent from. The engines count
//! them block by block, and an address in three blocks is in three of those counts.

use std::ops::Range;

use bitview_cohort::AddressTypeId;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Count, Height, OutputType, TypeIndex, Version};
use bitview_vecs::{Gather, compute_whole};
use rustc_hash::FxHashSet;
use vecdb::{AnyVec, ReadableVec, VecIndex};

use crate::Vecs;

/// Blocks whose outputs and inputs are read at once.
const READ_BLOCKS: usize = 64;
/// Bump when what counts as an active address changes.
const VERSION: Version = Version::ONE;
/// All addresses, then each type's.
const MEMBERS: usize = 1 + AddressTypeId::ALL.len();
/// Every member's kinds, in the order of an activity's `days_mut`.
pub const COUNTS: usize = MEMBERS * KINDS;
/// Sending, receiving, both and either.
pub const KINDS: usize = 4;

/// The two ways a block touches an address.
#[derive(Clone, Copy)]
enum Side {
    Paid,
    Spent,
}

/// The addresses a period's blocks paid or spent from, each once a side, and their counts by type.
#[derive(Default)]
pub struct Seen {
    /// An address is its type and its number in that type; the last bit is the side.
    addresses: FxHashSet<u64>,
    paid: [u64; AddressTypeId::ALL.len()],
    spent: [u64; AddressTypeId::ALL.len()],
    both: [u64; AddressTypeId::ALL.len()],
}

impl Seen {
    #[inline]
    fn add(&mut self, output_type: OutputType, index: TypeIndex, side: Side) {
        let Some(kind) = AddressTypeId::from_output_type(output_type) else {
            return;
        };
        let key = (output_type as u64) << 33 | (usize::from(index) as u64) << 1 | side as u64;
        if self.addresses.insert(key) {
            let kind = kind.index();
            match side {
                Side::Paid => self.paid[kind] += 1,
                Side::Spent => self.spent[kind] += 1,
            }
            self.both[kind] += u64::from(self.addresses.contains(&(key ^ 1)));
        }
    }
}

impl Gather for Seen {
    type Value = [Count; COUNTS];

    fn clear(&mut self) {
        self.addresses.clear();
        self.paid = Default::default();
        self.spent = Default::default();
        self.both = Default::default();
    }

    fn value(&self) -> Self::Value {
        let mut counts = [0; COUNTS];
        let (all, types) = counts.split_at_mut(KINDS);
        for (kind, counts) in types.as_chunks_mut::<KINDS>().0.iter_mut().enumerate() {
            let (spent, paid, both) = (self.spent[kind], self.paid[kind], self.both[kind]);
            *counts = [spent, paid, both, spent + paid - both];
            for (all, &count) in all.iter_mut().zip(&*counts) {
                *all += count;
            }
        }
        counts.map(Count::from)
    }
}

/// The rows of `blocks`, from each block's `first`.
fn rows<I: VecIndex>(
    first: &impl ReadableVec<Height, I>,
    rows: usize,
    blocks: &Range<usize>,
) -> Range<usize> {
    let at = |height| first.collect_one_at(height).map_or(rows, VecIndex::to_usize);
    at(blocks.start)..at(blocks.end)
}

impl Vecs {
    pub(crate) fn compute_days(
        &mut self,
        indexer: &Indexer,
        mappings: &MappingsVecs,
        exit: &Exit,
    ) -> Result<()> {
        let vecs = indexer.vecs();
        let (outputs, inputs) = (&vecs.outputs, &vecs.inputs);
        let version = [
            outputs.first_txout_index.version(),
            outputs.output_type.version(),
            outputs.type_index.version(),
            inputs.first_txin_index.version(),
            inputs.row.version(),
            inputs.type_index.version(),
        ]
        .into_iter()
        .fold(VERSION, |version, input| version + input);
        let gather = |seen: &mut Seen, blocks: Range<usize>| {
            let (mut types, mut indexes) = (Vec::new(), Vec::new());
            let mut spent = Vec::new();
            // The genesis output is in no address.
            let blocks = blocks.start.max(1)..blocks.end;
            for from in blocks.clone().step_by(READ_BLOCKS) {
                let blocks = from..blocks.end.min(from + READ_BLOCKS);
                let paid = rows(&outputs.first_txout_index, outputs.type_index.len(), &blocks);
                types.clear();
                indexes.clear();
                outputs
                    .output_type
                    .read_uncached_into_at(paid.start, paid.end, &mut types);
                outputs
                    .type_index
                    .read_uncached_into_at(paid.start, paid.end, &mut indexes);
                for (&output_type, &index) in types.iter().zip(&indexes) {
                    seen.add(output_type, index, Side::Paid);
                }
                let inputs_of = rows(&inputs.first_txin_index, inputs.type_index.len(), &blocks);
                spent.clear();
                indexes.clear();
                inputs
                    .row
                    .read_uncached_into_at(inputs_of.start, inputs_of.end, &mut spent);
                inputs
                    .type_index
                    .read_uncached_into_at(inputs_of.start, inputs_of.end, &mut indexes);
                for (row, &index) in spent.iter().zip(&indexes) {
                    seen.add(row.output_type, index, Side::Spent);
                }
            }
            Ok(())
        };
        let members = std::iter::once(&mut *self.all).chain(self.types.iter_mut());
        let days = members
            .flat_map(|member| member.activity.days_mut())
            .collect::<Vec<_>>();
        compute_whole(
            <[_; COUNTS]>::try_from(days).unwrap_or_else(|_| unreachable!("a day's every count")),
            &mut self.open_day,
            version,
            &mappings.first_height.day1,
            usize::from(indexer.compute_start().height)..vecs.blocks.blockhash.len(),
            gather,
            exit,
        )
    }
}
