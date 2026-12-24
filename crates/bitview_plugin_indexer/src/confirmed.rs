// Outsiders choose txids and outpoints: maps over them take std's keyed SipHash.
use std::collections::HashMap;

use bitcoin::{Script, ScriptBuf, Transaction, Weight, consensus::deserialize};
use bitview_primitives::{Lengths, TxOutIndex, TypeIndex};
use bitview_error::{Error, Result};
use bitview_reader::{RawBatchRead, RawBytesBatch};
use bitview_primitives::{AddressBytes, BlkPosition, OutputType, PrevoutScript, RawWitness, Sats, TxIndex, TxOut, Txid, TxidPrefix, Vout, hash160, sha256};
use vecdb::{NoCache, PcodecStrategy, ReadOnlyCompressedVec, ReadableVec, Ro, StorageMode, VecIndex};

use crate::{
    Indexer, UtxoKey, processor::transaction::analysis::policy::is_dust, readers::AddrReaders,
};

/// Reads of confirmed transactions: their bytes from the block files.
impl<M: StorageMode> Indexer<M> {
    /// One indexed transaction, decoded. The caller's pin covers `index`.
    pub fn read_tx(&self, index: TxIndex) -> Result<Transaction> {
        let (position, size) = self.tx_place(index)?;
        self.read_tx_at(position, size)
    }

    /// One indexed transaction, decoded, from the position and size the caller read.
    fn read_tx_at(&self, position: BlkPosition, size: usize) -> Result<Transaction> {
        decode_tx(&self.read_tx_bytes_at(position, size)?)
    }

    /// Indexed transactions' raw consensus bytes as the block files hold them, read as one
    /// contiguous arena batch without decoding into `bitcoin::Transaction`.
    pub fn read_tx_bytes_batch(&self, places: &[(BlkPosition, usize)]) -> Result<RawBytesBatch> {
        self.start_tx_bytes_batch(places)?.finish()
    }

    /// [`Self::read_tx_bytes_batch`] in two steps, for a caller with more to read meanwhile.
    pub fn start_tx_bytes_batch<'a>(
        &self,
        places: &'a [(BlkPosition, usize)],
    ) -> Result<RawBatchRead<'a>> {
        debug_assert!(
            places
                .iter()
                .all(|&(_, size)| size as u64 <= Weight::MAX_BLOCK.to_wu()),
            "a transaction larger than a block is a corrupt column"
        );
        self.reader().start_raw_batch(places)
    }

    /// Where the block files hold an indexed transaction, and how many bytes of it.
    fn tx_place(&self, index: TxIndex) -> Result<(BlkPosition, usize)> {
        let row = self
            .vecs()
            .transactions
            .row
            .collect_one(index)
            .ok_or(Error::Internal("Indexed transaction metadata missing"))?;
        Ok((row.position, *row.total_size as usize))
    }

    /// The index wrote the position and size from this node's block files, so the bytes there
    /// are the transaction: nothing is hashed to check it again.
    pub fn read_tx_bytes_at(&self, position: BlkPosition, size: usize) -> Result<Vec<u8>> {
        // Serialized bytes cannot exceed weight: a larger size is a corrupt column.
        debug_assert!(
            size as u64 <= Weight::MAX_BLOCK.to_wu(),
            "{size} bytes at {position:?}"
        );
        self.reader().read_raw_bytes(position, size)
    }

    /// The positions of a transaction's dust outputs, by the rule its `DUST_OUTPUT` flag follows.
    ///
    /// It reads the transaction from the block files, as the server's transaction reads do: the dust
    /// rule needs output scripts the indexer doesn't store for every type (bare multisig and unknown
    /// scripts, whose threshold depends on their length). It is called only for the rare fee-less
    /// transaction flagged with a dust output, so almost every block reads nothing; storing a dust
    /// position per transaction instead would cost a column over every transaction.
    pub fn dust_outputs(&self, index: TxIndex) -> Result<Vec<Vout>> {
        let transaction = self.read_tx(index)?;
        Ok(transaction
            .output
            .iter()
            .enumerate()
            .filter(|(_, output)| {
                let script = &output.script_pubkey;
                is_dust(output.value, OutputType::from(script), script)
            })
            .map(|(vout, _)| Vout::from(vout))
            .collect())
    }
}

/// Reads of confirmed transactions' outputs, and of the outputs they spend.
impl Indexer<Ro> {
    /// Transaction output ranges as published at `safe`.
    pub fn output_ranges(&self, safe: Lengths) -> OutputRanges {
        OutputRanges {
            first_txout: self.vecs().transactions.first_txout_index.clone(),
            safe,
        }
    }

    pub fn output_scripts(&self) -> OutputScripts<'_> {
        OutputScripts {
            indexer: self,
            addrs: self.vecs().addrs.addr_readers(),
            parent: None,
        }
    }

    /// The confirmed outputs `holes` spend, as published at `safe` (the caller's pin); misses
    /// (unknown or unpublished parents, invalid outputs) are left out.
    pub fn prevouts(
        &self,
        holes: &[(Txid, Vout)],
        safe: Lengths,
    ) -> HashMap<(Txid, Vout), TxOut> {
        let mut resolved = HashMap::new();
        if holes.is_empty() {
            return resolved;
        }
        let vecs = self.vecs();
        let txid_reader = vecs.transactions.txid.reader();
        let output_type_reader = vecs.outputs.output_type.reader();
        let value_reader = vecs.outputs.value.reader();
        let mut scripts = self.output_scripts();
        // A confirmed unspent output with an address or empty script: a UTXO-store lookup (which
        // carries the value, but for a large one) and the txid check.
        let unspent = |scripts: &mut OutputScripts, txid: Txid, vout: Vout| -> Option<TxOut> {
            let key = UtxoKey::new(TxidPrefix::from(txid), u32::from(vout));
            let utxo = self.stores().utxos().get(&key).ok()??;
            let (tx_index, txout, output_type, type_index) = (
                utxo.tx_index(),
                utxo.txout_index(),
                utxo.output_type(),
                utxo.type_index(),
            );
            if script_in_parent(output_type)
                || tx_index >= safe.tx_index
                || txout >= safe.txout_index
                || type_index >= safe.to_type_index(output_type)
                || txid_reader.try_get(tx_index)? != txid
            {
                return None;
            }
            // A large value is a second lookup; spent in between, it misses like the entry.
            let value = self.stores().utxos().value(&key, &utxo).ok()?;
            let script_pubkey = scripts
                .get_script_buf(Some((tx_index, vout)), output_type, type_index, value)
                .ok()?;
            Some(TxOut::from((script_pubkey, value)))
        };
        // The rest (unknown, unsafe or spent-above-safe parents; scripts kept only in the parent)
        // go through the parent transaction's indexed outputs, grouped so each parent decodes
        // once.
        let mut parents: HashMap<Txid, Vec<Vout>> = HashMap::new();
        for &(txid, vout) in holes {
            match unspent(&mut scripts, txid, vout) {
                Some(txout) => {
                    resolved.insert((txid, vout), txout);
                }
                None => parents.entry(txid).or_default().push(vout),
            }
        }
        let (indexes, parents): (Vec<TxIndex>, Vec<(Txid, Vec<Vout>)>) = parents
            .into_iter()
            .filter_map(|(txid, vouts)| {
                let index = self.stores().tx_index(&TxidPrefix::from(txid)).ok()??;
                (index < safe.tx_index && txid_reader.try_get(index) == Some(txid))
                    .then_some((index, (txid, vouts)))
            })
            .unzip();
        let outputs = self.output_ranges(safe).get_all(&indexes);
        for ((prev_tx_index, (prev_txid, vouts)), outputs) in
            indexes.into_iter().zip(parents).zip(outputs)
        {
            let Some(outputs) = outputs else {
                continue;
            };
            resolved.extend(vouts.into_iter().filter_map(|vout| {
                let txout = outputs.get(vout)?;
                let output_type: OutputType = output_type_reader.try_get(txout)?;
                // A page decode: only a hole the UTXO store can't answer gets here.
                let type_index: TypeIndex = vecs.outputs.type_index.collect_one(txout)?;
                let value: Sats = value_reader.try_get(txout)?;
                if type_index >= safe.to_type_index(output_type) {
                    return None;
                }
                let script_pubkey = scripts
                    .get_script_buf(Some((prev_tx_index, vout)), output_type, type_index, value)
                    .ok()?;
                Some(((prev_txid, vout), TxOut::from((script_pubkey, value))))
            }));
        }
        resolved
    }
}

/// A transaction's outputs: `len` of them from `first`.
#[derive(Debug, Clone, Copy)]
pub struct OutputRange {
    pub first: TxOutIndex,
    pub len: usize,
}

impl OutputRange {
    /// Output `vout`, `None` past the transaction's outputs.
    #[inline]
    pub fn get(self, vout: Vout) -> Option<TxOutIndex> {
        (usize::from(vout) < self.len).then(|| self.first + vout)
    }
}

/// Transaction output ranges as published at a pin: a transaction's outputs run from its first
/// output to the next transaction's, the published output length for the last one.
pub struct OutputRanges {
    first_txout: ReadOnlyCompressedVec<TxIndex, TxOutIndex, PcodecStrategy<TxOutIndex>, NoCache>,
    safe: Lengths,
}

impl OutputRanges {
    /// The rows holding both boundaries of each transaction, sorted.
    fn rows(&self, transactions: &[TxIndex]) -> Vec<usize> {
        let mut rows: Vec<usize> = transactions
            .iter()
            .flat_map(|&tx| [tx, tx.incremented()])
            .filter(|&tx| tx < self.safe.tx_index)
            .map(VecIndex::to_usize)
            .collect();
        rows.sort_unstable();
        rows.dedup();
        rows
    }

    /// Starts reading what [`Self::get_all`] of the same transactions reads, for a caller that
    /// asks for other columns' pages too before it reads any.
    pub fn prefetch_all(&self, transactions: &[TxIndex]) {
        self.first_txout.prefetch_all_at(&self.rows(transactions));
    }

    /// Each transaction's outputs, in the order asked, their pages unpacked once each. `None` for
    /// an unpublished transaction or boundaries outside the published outputs.
    pub fn get_all(&self, transactions: &[TxIndex]) -> Vec<Option<OutputRange>> {
        let rows = self.rows(transactions);
        let firsts = self.first_txout.read_sorted_at(&rows);
        let first_of = |tx: TxIndex| firsts.get(rows.binary_search(&tx.to_usize()).ok()?).copied();
        let outputs = |&tx: &TxIndex| {
            let first = first_of(tx)?;
            let next_tx = tx.incremented();
            let next = if next_tx < self.safe.tx_index {
                first_of(next_tx)?
            } else {
                self.safe.txout_index
            };
            let len = usize::from(next).checked_sub(usize::from(first))?;
            (next <= self.safe.txout_index).then_some(OutputRange { first, len })
        };
        transactions.iter().map(outputs).collect()
    }

    /// [`Self::get_all`] of one transaction.
    pub fn get(&self, tx: TxIndex) -> Option<OutputRange> {
        self.get_all(&[tx]).pop()?
    }
}

/// Whether an input spending an output of this type can show its script: the types
/// [`RevealedScripts::get`] rebuilds, given the spend's usual shape. The same four as
/// [`revealed_preimage`] matches just below: a type added to one is added to the other.
pub fn spend_reveals_script(output_type: OutputType) -> bool {
    matches!(
        output_type,
        OutputType::P2PKH | OutputType::P2SH | OutputType::P2WPKH | OutputType::P2WSH
    )
}

/// The address a revealed preimage hashes to.
type HashToAddress = fn(&[u8]) -> AddressBytes;

/// The preimage a spend of `output_type` reveals and the address its hash makes.
fn revealed_preimage<'a>(
    output_type: OutputType,
    script_sig: &'a [u8],
    witness: RawWitness<'a>,
) -> Option<(&'a [u8], HashToAddress)> {
    let last_push = || {
        Script::from_bytes(script_sig)
            .redeem_script()
            .map(Script::as_bytes)
    };
    Some(match output_type {
        OutputType::P2PKH => (last_push()?, |key| AddressBytes::P2PKH(hash160(key).into())),
        OutputType::P2SH => (last_push()?, |script| AddressBytes::P2SH(hash160(script).into())),
        OutputType::P2WPKH if witness.len() == 2 => {
            (witness.nth(1)?, |key| AddressBytes::P2WPKH(hash160(key).into()))
        }
        OutputType::P2WSH => (witness.last()?, |script| AddressBytes::P2WSH(sha256(script).into())),
        _ => return None,
    })
}

/// The scripts of the outputs a run of inputs spends, rebuilt from the inputs where they show
/// them. The last one is kept: a consolidation spends one key or script many times in a row,
/// and hashing it again is most of the work.
#[derive(Default)]
pub struct RevealedScripts<'a> {
    last: Option<(OutputType, &'a [u8], PrevoutScript)>,
}

impl<'a> RevealedScripts<'a> {
    /// The script of the output an input spends, rebuilt directly from its raw `.blk` slices
    /// for the types whose script commits to a hash consensus checks against the spend: the
    /// scriptSig's last push for P2PKH (the key) and P2SH (the redeem script, whatever it holds:
    /// wrapped segwit, multisig), witness item 1 for P2WPKH, the last witness item for P2WSH.
    /// Exact for every input checked (3.57 billion, 2026-11-18), and a hash instead of a random
    /// read of the address store. `None` for every other type (P2TR, P2A, P2PK, bare multisig,
    /// unknown), for a scriptSig that isn't push-only or doesn't end in a data push (an `OP_n`
    /// pushes none) and for a witness of another shape: the caller reads those with
    /// [`OutputScripts::get`].
    pub fn get(
        &mut self,
        output_type: OutputType,
        script_sig: &'a [u8],
        witness: RawWitness<'a>,
    ) -> Option<PrevoutScript> {
        let (preimage, addr) = revealed_preimage(output_type, script_sig, witness)?;
        if let Some((last_type, last, script)) = &self.last
            && *last_type == output_type
            && *last == preimage
        {
            return Some(script.clone());
        }
        let script = PrevoutScript::from_addr_bytes(&addr(preimage));
        self.last = Some((output_type, preimage, script.clone()));
        Some(script)
    }
}

/// The output types whose scripts the indexer does not keep: read from their transaction.
pub fn script_in_parent(output_type: OutputType) -> bool {
    matches!(
        output_type,
        OutputType::P2MS | OutputType::UnknownScript | OutputType::OpReturn
    )
}

/// Rebuilds indexed outputs' scripts: empty, from their address bytes, or from their transaction
/// for the types whose scripts the indexer does not keep (P2MS, unknown, OP_RETURN) and for lazy
/// `.blk`-backed address types when the parent `(tx_index, vout)` is already known, the last
/// parent decoded kept for its next outputs.
pub struct OutputScripts<'a> {
    indexer: &'a Indexer<Ro>,
    addrs: AddrReaders,
    parent: Option<(TxIndex, Transaction)>,
}

impl OutputScripts<'_> {
    /// Advises the address files for a batch of `(output_type, type_index)` lookups sorted by
    /// `(output_type, type_index)`.
    pub fn prefetch(&self, lookups: &[(OutputType, TypeIndex)]) {
        for group in lookups.chunk_by(|a, b| a.0 == b.0) {
            self.addrs
                .prefetch_all(group[0].0, group.iter().map(|&(_, index)| index));
        }
    }

    fn get_script_buf(
        &mut self,
        parent: Option<(TxIndex, Vout)>,
        output_type: OutputType,
        type_index: TypeIndex,
        value: Sats,
    ) -> Result<ScriptBuf> {
        self.get(parent, output_type, type_index, value)
            .map(PrevoutScript::into_script_buf)
    }

    /// Zero-allocation script reconstruction for standard address and empty scripts.
    pub fn get(
        &mut self,
        parent: Option<(TxIndex, Vout)>,
        output_type: OutputType,
        type_index: TypeIndex,
        value: Sats,
    ) -> Result<PrevoutScript> {
        if output_type == OutputType::EmptyScript {
            return Ok(PrevoutScript::EMPTY);
        }
        // For lazy `.blk`-backed address types, read directly from the known parent tx (reusing
        // `self.parent`) rather than resolving via the address's first funding transaction.
        let read_parent =
            script_in_parent(output_type) || (parent.is_some() && self.addrs.is_lazy(output_type));
        if !read_parent {
            return self
                .addrs
                .get(output_type, type_index)
                .map(|addr| PrevoutScript::from_addr_bytes(&addr))
                .ok_or(Error::Internal("Indexed output address missing"));
        }
        let Some((tx_index, vout)) = parent else {
            return Err(Error::Internal("Indexed output parent missing"));
        };
        let parent = match &mut self.parent {
            Some((index, parent)) if *index == tx_index => parent,
            slot => &mut slot.insert((tx_index, self.indexer.read_tx(tx_index)?)).1,
        };
        parent
            .output
            .get(usize::from(vout))
            .filter(|output| output.value.to_sat() == u64::from(value))
            .map(|output| PrevoutScript::from_slice(output.script_pubkey.as_bytes()))
            .ok_or(Error::Internal(
                "Indexed output missing from its transaction",
            ))
    }
}

fn decode_tx(bytes: &[u8]) -> Result<Transaction> {
    deserialize(bytes).map_err(|_| Error::Internal("Invalid indexed transaction encoding"))
}
