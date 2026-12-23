use bitview_primitives::{Height, Lengths, OutputType, TypeIndex};
use vecdb::{
    AnyStoredVec, CachePolicy, PcoVec, PcoVecValue, ReadableVec, VecIndex, VecValue, WritableVec,
};

use crate::{AddrsVecs, Vecs};

pub trait IndexerLengths: Sized {
    /// All but the addresses' ([`push_addr_first_indexes`]), which the first sync numbers later.
    fn push(&self, vecs: &mut Vecs);
    /// Numbers one more output of a type without addresses, among those of its type.
    fn number_output(&mut self, output_type: OutputType) -> TypeIndex;
    /// Local lengths before `height`; `None` when a boundary is missing.
    fn at(height: Height, vecs: &Vecs) -> Option<Self>;
}

impl IndexerLengths for Lengths {
    fn push(&self, vecs: &mut Vecs) {
        let height = self.height;
        vecs.transactions
            .first_tx_index
            .debug_checked_push(height, self.tx_index);
        vecs.inputs
            .first_txin_index
            .debug_checked_push(height, self.txin_index);
        vecs.outputs
            .first_txout_index
            .debug_checked_push(height, self.txout_index);
        vecs.scripts
            .empty_script
            .first_index
            .debug_checked_push(height, self.empty_script_output_index);
        vecs.scripts
            .p2ms
            .first_index
            .debug_checked_push(height, self.p2ms_output_index);
        vecs.op_return
            .first_index
            .debug_checked_push(height, self.op_return_output_index);
        vecs.scripts
            .unknown_script
            .first_index
            .debug_checked_push(height, self.unknown_script_output_index);
    }

    #[inline]
    fn number_output(&mut self, output_type: OutputType) -> TypeIndex {
        match output_type {
            OutputType::OpReturn => self.op_return_output_index.copy_then_increment(),
            OutputType::P2MS => self.p2ms_output_index.copy_then_increment(),
            OutputType::EmptyScript => self.empty_script_output_index.copy_then_increment(),
            OutputType::UnknownScript => self.unknown_script_output_index.copy_then_increment(),
            _ => unreachable!("an address is numbered by its hash"),
        }
    }

    fn at(height: Height, vecs: &Vecs) -> Option<Self> {
        collect_at(height, vecs)
    }
}

fn collect_at(height: Height, vecs: &Vecs) -> Option<Lengths> {
    let mut lengths = Lengths {
        empty_script_output_index: next_index(
            &vecs.scripts.empty_script.first_index,
            &vecs.scripts.empty_script.to_tx_index,
            height,
        )?,
        height,
        p2ms_output_index: next_index(
            &vecs.scripts.p2ms.first_index,
            &vecs.scripts.p2ms.to_tx_index,
            height,
        )?,
        op_return_output_index: next_index(
            &vecs.op_return.first_index,
            &vecs.op_return.to_tx_index,
            height,
        )?,
        tx_index: next_index(
            &vecs.transactions.first_tx_index,
            &vecs.transactions.txid,
            height,
        )?,
        txin_index: next_index(
            &vecs.inputs.first_txin_index,
            &*vecs.inputs.txout_index,
            height,
        )?,
        txout_index: next_index(&vecs.outputs.first_txout_index, &vecs.outputs.value, height)?,
        unknown_script_output_index: next_index(
            &vecs.scripts.unknown_script.first_index,
            &vecs.scripts.unknown_script.to_tx_index,
            height,
        )?,
        ..Lengths::default()
    };
    collect_addr_indexes(&mut lengths, vecs)?;
    Some(lengths)
}

macro_rules! addr_lengths {
    ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
        pub(crate) fn push_addr_first_indexes(lengths: &Lengths, addrs: &mut AddrsVecs) {
            $(addrs
                .$field
                .first_index
                .debug_checked_push(lengths.height, lengths.$length);)+
        }

        fn collect_addr_indexes(lengths: &mut Lengths, vecs: &Vecs) -> Option<()> {
            $(lengths.$length = next_index_len(
                &vecs.addrs.$field.first_index,
                vecs.addrs.$field.len(),
                lengths.height,
            )?;)+
            Some(())
        }
    };
}

bitview_primitives::with_address_storage_types!(addr_lengths);

/// Per-type next index before `next_height`; `None` when the boundary is missing.
fn next_index<I, T>(
    height_to_index: &PcoVec<Height, I, impl CachePolicy>,
    values: &impl ReadableVec<I, T>,
    next_height: Height,
) -> Option<I>
where
    I: VecIndex + PcoVecValue + From<usize>,
    T: VecValue,
{
    next_index_len(height_to_index, values.len(), next_height)
}

fn next_index_len<I>(
    height_to_index: &PcoVec<Height, I, impl CachePolicy>,
    values_len: usize,
    next_height: Height,
) -> Option<I>
where
    I: VecIndex + PcoVecValue + From<usize>,
{
    let h = Height::from(height_to_index.stamp());
    if next_height.is_zero() {
        Some(I::from(0))
    } else if h.incremented() == next_height {
        Some(I::from(values_len))
    } else {
        height_to_index.collect_one(next_height)
    }
}
