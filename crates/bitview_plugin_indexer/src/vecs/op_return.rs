use bitview_primitives::{Bytes, Bytes32, OpReturnKind, OpReturnOutputIndex};
use bitview_traversable::{Compact, Traversable};
use bitview_error::Result;
use bitview_primitives::{Height, TxIndex, Version};
use vecdb::{Database, ImportableVec, PcoVec, Rw, StorageMode};

use crate::recount;

#[derive(Traversable)]
pub struct OpReturnVecs<M: StorageMode = Rw> {
    /// Zero-based OP_RETURN-output index at which the indexed block begins,
    /// equal to the number of OP_RETURN outputs in all preceding blocks.
    #[traversable(lead = "First OP_RETURN output: the number a block's first OP_RETURN output gets, counting them all from 0.")]
    pub first_index: M::Stored<PcoVec<Height, OpReturnOutputIndex>>,
    /// The transaction containing the `OP_RETURN` output.
    #[traversable(rename = "tx_index")]
    #[traversable(lead = "Transaction of an OP_RETURN output: the number of the transaction that made it.")]
    pub to_tx_index: M::Stored<PcoVec<OpReturnOutputIndex, TxIndex>>,
    /// Heuristic classification of the indexed OP_RETURN output from the first
    /// non-empty pushed-data prefix, or from the full post-OP_RETURN byte count
    /// for length-based formats. `runes` is recognized from an immediate
    /// `OP_13` from block 840,000 (the protocol's activation) and `witness_commitment` from the BIP141 header; a payload
    /// without a non-empty push is `empty`, and other unmatched payloads are
    /// `text`, `bare_hash`, or `unknown`.
    #[traversable(rename = "protocol")]
    #[traversable(lead = "Protocol of an OP_RETURN output: who wrote it, as far as its first bytes or its length tell.")]
    pub kind: M::Stored<PcoVec<OpReturnOutputIndex, OpReturnKind>>,
    /// Number of serialized locking-script bytes after the initial
    /// `OP_RETURN` opcode, including push opcodes and push-length prefixes.
    #[traversable(accumulation = Flow)]
    #[traversable(lead = "Bytes after OP_RETURN: how long the rest of the script is.")]
    pub post_op_return_bytes: Compact<PcoVec<OpReturnOutputIndex, Bytes32>, Bytes, M>,
}

impl OpReturnVecs {
    pub fn import(db: &Database, version: Version) -> Result<Self> {
        let (first_index, to_tx_index, kind, post_op_return_bytes) = parallel_import! {
            first_index = PcoVec::import(db, "first_op_return_output_index", version),
            to_tx_index = PcoVec::import(db, "op_return_output_tx_index", version),
            kind = PcoVec::import(db, "op_return_protocol", recount::version("op_return_protocol", version)),
            post_op_return_bytes =
                PcoVec::import(db, "post_op_return_bytes", version).map(Compact::new),
        };
        Ok(Self {
            first_index,
            to_tx_index,
            kind,
            post_op_return_bytes,
        })
    }
}
