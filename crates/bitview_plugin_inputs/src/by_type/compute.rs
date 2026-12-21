use std::iter;

use bitview_cohort::OutputTypeId;
use bitview_plugin_indexer::Indexer;
use bitview_vecs::{CoinbasePolicy, compute_type_counts};
use bitview_error::Result;
use bitview_exit::Exit;
use vecdb::{AnyVec, VecIndex};

use super::Vecs;

impl Vecs {
    pub(crate) fn compute(&mut self, indexer: &Indexer, exit: &Exit) -> Result<()> {
        let txs = &indexer.vecs().transactions;
        let rows = &indexer.vecs().inputs.row;
        let txid_len = txs.txid.len();
        let entries_len = rows.len();
        compute_type_counts(
            self.count_stored
                .iter_typed_mut()
                .zip(self.tx_count_stored.iter_mut())
                .map(|((kind, entries), txs)| (kind.index(), entries, txs)),
            &txs.first_tx_index,
            txid_len,
            entries_len,
            indexer.compute_start().height,
            rows.version()
                + txs.first_tx_index.version()
                + txs.row.version()
                + txs.txid.version(),
            CoinbasePolicy::Skip,
            |first_tx, tx_end| {
                let mut rows = txs.row.range_cursor_at(first_tx, tx_end);
                iter::from_fn(move || rows.next().map(|row| row.first_txin_index.to_usize()))
            },
            |first_entry, entry_end| {
                let mut rows = rows.range_cursor_at(first_entry, entry_end);
                move |count, target: Option<&mut [u64; OutputTypeId::COUNT]>| match target {
                    Some(entries) => {
                        let mut mask = 0u16;
                        rows.for_each(count, |row| {
                            let slot = OutputTypeId::from_output_type(row.output_type).index();
                            entries[slot] += 1;
                            mask |= 1u16 << slot;
                        });
                        mask
                    }
                    None => {
                        rows.advance(count);
                        0
                    }
                }
            },
            exit,
        )
    }
}
