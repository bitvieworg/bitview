use std::path::Path;

use bitview_primitives::Index;
use bitview_traversable::Traversable;
use brk_error::Result;
use brk_reader::Reader;
use brk_types::{Height, Version};
use rayon::prelude::*;
use vecdb::{AnyStoredVec, AnyVec, Database, Rw, Stamp, StorageMode};

use crate::Lengths;

const PAGE_SIZE: usize = 4096;

pub mod addrs;
pub mod blocks;
pub mod inputs;
pub mod lazy_mapped;
pub mod op_return;
pub mod outputs;
pub mod scripts;
pub mod transactions;

pub use addrs::*;
pub use blocks::*;
pub use inputs::*;
pub use op_return::*;
pub use outputs::*;
pub use scripts::*;
pub use transactions::*;

#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,
    pub blocks: BlocksVecs<M>,
    pub transactions: TransactionsVecs<M>,
    pub inputs: InputsVecs<M>,
    pub outputs: OutputsVecs<M>,
    #[traversable(rename = "addresses")]
    pub addrs: AddrsVecs<M>,
    pub scripts: ScriptsVecs<M>,
    pub op_return: OpReturnVecs<M>,
}

impl Vecs {
    pub fn import(parent: &Path, version: Version, reader: &Reader) -> Result<Self> {
        let path = parent.join("vecs");
        Self::open(&path, version, reader).map_err(|error| error.opening_storage(&path))
    }

    fn open(path: &Path, version: Version, reader: &Reader) -> Result<Self> {
        let db = Database::open(path)?;
        db.set_min_len(PAGE_SIZE * 60_000_000)?;

        let (blocks, transactions, outputs, scripts, op_return) = parallel_import! {
            blocks = BlocksVecs::import(&db, version),
            transactions = TransactionsVecs::import(&db, version),
            outputs = OutputsVecs::import(&db, version),
            scripts = ScriptsVecs::import(&db, version),
            op_return = OpReturnVecs::import(&db, version),
        };
        let resolver = TxOutResolver::new(
            &outputs.first_txout_index,
            &transactions.first_tx_index,
            &transactions.first_txout_index,
        );
        let blk = BlkSource::new(
            &transactions.position,
            &*transactions.total_size,
            &transactions.txid,
            reader,
        );
        let (inputs, addrs) = parallel_import! {
            inputs = InputsVecs::import(&db, version, resolver.clone()),
            addrs = AddrsVecs::import(&db, version, resolver.clone(), blk.clone()),
        };

        let this = Self {
            db,
            blocks,
            transactions,
            inputs,
            outputs,
            addrs,
            scripts,
            op_return,
        };

        this.db.retain_accessed_regions()?;
        this.db.compact()?;

        Ok(this)
    }

    /// Truncates every stored vec to its index's length in `starting_lengths`, stamped as of the
    /// block before them.
    pub fn rollback_if_needed(&mut self, starting_lengths: &Lengths) -> Result<()> {
        let stamp = stamp_of(starting_lengths);
        self.blocks.reset_median_window();
        self.addrs.clear_pending_lazy_bytes();
        for vec in self.iter_any_stored_mut() {
            let len = len_in(starting_lengths, vec.index_type_name());
            vec.update_stamp(stamp);
            vec.any_truncate_if_needed_at(len)?;
        }
        Ok(())
    }

    /// Whether every stored vec holds exactly `lengths`: its index's rows, stamped as of the block
    /// before them. While `h2i_deferred` is set, the deferred address-index vectors
    /// (`outputs.type_index`, `inputs.type_index`, `addrs.*`) are expected to remain empty.
    pub fn holds_for(&self, lengths: &Lengths, h2i_deferred: bool) -> bool {
        let stamp = stamp_of(lengths);
        self.iter_any_stored_vec().all(|vec| {
            if h2i_deferred && is_deferred_h2i_vec(vec) {
                vec.len() == 0
            } else {
                vec.stamp() == stamp && vec.len() == len_in(lengths, vec.index_type_name())
            }
        })
    }

    pub fn holds(&self, lengths: &Lengths) -> bool {
        self.holds_for(lengths, false)
    }

    /// Truncates the deferred address-index vectors back to 0 (for clean recovery if Pass 2 was
    /// interrupted before committing).
    pub fn reset_deferred_h2i_vecs(&mut self) -> Result<()> {
        let mut truncated = false;
        for vec in self.iter_any_stored_mut() {
            if is_deferred_h2i_vec(vec) && vec.len() > 0 {
                vec.update_stamp(Stamp::default());
                vec.any_truncate_if_needed_at(0)?;
                vec.stamped_write(Stamp::default())?;
                truncated = true;
            }
        }
        if truncated {
            self.db.flush();
        }
        Ok(())
    }

    pub fn flush(&mut self, lengths: &Lengths) -> Result<()> {
        self.flush_for(lengths, false)
    }

    pub fn flush_for(&mut self, lengths: &Lengths, h2i_deferred: bool) -> Result<()> {
        self.write_for(lengths, h2i_deferred)?;
        self.db.flush();
        Ok(())
    }

    /// Writes every stored vec, stamped as of the block before `lengths`.
    pub fn write(&mut self, lengths: &Lengths) -> Result<()> {
        self.write_for(lengths, false)
    }

    pub fn write_for(&mut self, lengths: &Lengths, h2i_deferred: bool) -> Result<()> {
        self.blocks.compute_median_times();
        let stamp = stamp_of(lengths);
        let vecs = self.iter_any_stored_mut().collect::<Vec<_>>();
        let count = vecs.len();
        vecs.into_par_iter().try_for_each(|vec| {
            if h2i_deferred && is_deferred_h2i_vec(vec) {
                Ok(())
            } else {
                vec.stamped_write(stamp)
            }
        })?;
        self.addrs.clear_pending_lazy_bytes();
        debug_assert_eq!(
            self.iter_any_stored_vec().count(),
            count,
            "the stored vecs listed by reference differ from the struct's"
        );
        Ok(())
    }

    pub fn db(&self) -> &Database {
        &self.db
    }

    pub fn next_height(&self) -> Height {
        if self.blocks.blockhash.is_empty() {
            return Height::ZERO;
        }
        let min_stamp = self
            .iter_any_stored_vec()
            .map(|vec| vec.stamp())
            .min()
            .unwrap();
        Height::from(min_stamp).incremented()
    }

    fn iter_any_stored_vec(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        self.blocks
            .iter_any()
            .chain(self.transactions.iter_any())
            .chain(self.inputs.iter_any())
            .chain(self.outputs.iter_any())
            .chain(self.addrs.iter_any())
            .chain(self.scripts.iter_any())
            .chain(self.op_return.iter_any())
    }
}

/// The stamp of vectors holding `lengths`: the block before them (zero when empty).
fn stamp_of(lengths: &Lengths) -> Stamp {
    Stamp::from(lengths.last_height().unwrap_or_default())
}

/// A stored vec's length in `lengths`, by the name of its index.
fn len_in(lengths: &Lengths, index_type_name: &str) -> usize {
    Index::try_from(index_type_name)
        .ok()
        .and_then(|index| lengths.get(index))
        .expect("an index the indexer counts")
}

fn is_deferred_h2i_vec(vec: &dyn AnyStoredVec) -> bool {
    matches!(
        vec.name(),
        "type_index"
            | "first_p2pk65_address_index"
            | "p2pk65_bytes"
            | "first_p2pk33_address_index"
            | "p2pk33_bytes"
            | "first_p2pkh_address_index"
            | "p2pkh_first_txout"
            | "first_p2sh_address_index"
            | "p2sh_first_txout"
            | "first_p2wpkh_address_index"
            | "p2wpkh_first_txout"
            | "first_p2wsh_address_index"
            | "p2wsh_first_txout"
            | "first_p2tr_address_index"
            | "p2tr_bytes"
            | "first_p2a_address_index"
            | "p2a_bytes"
    )
}
