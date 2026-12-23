pub mod resolver;
pub mod source;

pub use resolver::InputResolver;
pub use source::InputSource;

use bitview_primitives::{
    ByAddrType, TxInIndex, TypeIndex,
};
use bitview_store::Store;
use bitview_primitives::{OutPoint, OutputType, Sats, Txid, TxidPrefix, Unit};
use vecdb::{PcoVec, WritableVec, unlikely};

use super::{transaction::ComputedTx, txout::ProcessedOutput};
use crate::stores::{AddrIndexOutPoint, AddrIndexTxIndex, UtxoKey, Utxos};

#[allow(clippy::too_many_arguments)]
pub fn finalize_inputs(
    txs: &[ComputedTx],
    base_txin_index: TxInIndex,
    type_indexes: &mut PcoVec<TxInIndex, TypeIndex>,
    mut addr_tx_index_stores: Option<&mut ByAddrType<Store<AddrIndexTxIndex, Unit>>>,
    mut addr_outpoint_stores: Option<&mut ByAddrType<Store<AddrIndexOutPoint, Unit>>>,
    utxos: &mut Utxos,
    txins: &[InputSource],
    txouts: &[ProcessedOutput],
) {
    for ct in txs {
        let tx_index = ct.tx_index;
        let first_txin = base_txin_index + TxInIndex::from(ct.input_offset);

        for (vin, (input_source, txin)) in ct.inputs(txins).iter().zip(&ct.tx.input).enumerate() {
            let txin_index = first_txin + TxInIndex::from(vin);
            let (outpoint, output_type, type_index, value) = match input_source {
                InputSource::PreviousBlock {
                    outpoint,
                    output_type,
                    type_index,
                    value,
                    ..
                } => (*outpoint, *output_type, *type_index, *value),
                InputSource::Coinbase => (
                    OutPoint::COINBASE,
                    OutputType::UnknownScript,
                    TypeIndex::COINBASE,
                    Sats::MAX,
                ),
                InputSource::SameBlock {
                    outpoint,
                    txout_offset,
                    value,
                    ..
                } => {
                    let output = &txouts[*txout_offset];
                    (
                        *outpoint,
                        output.output_type,
                        output.resolved_type_index(),
                        *value,
                    )
                }
            };

            if !matches!(input_source, InputSource::Coinbase) {
                let previous_output = &txin.previous_output;
                let txid = <&Txid>::from(&previous_output.txid);
                utxos.remove(
                    UtxoKey::new(TxidPrefix::from(txid), previous_output.vout),
                    value,
                );
            }

            type_indexes.debug_checked_push(txin_index, type_index);

            if unlikely(!output_type.is_addr()) {
                continue;
            }
            if let Some(stores) = addr_tx_index_stores.as_deref_mut() {
                stores
                    .get_mut_unwrap(output_type)
                    .insert(AddrIndexTxIndex::from((type_index, tx_index)), Unit);
            }

            if let Some(stores) = addr_outpoint_stores.as_deref_mut() {
                stores
                    .get_mut_unwrap(output_type)
                    .remove(AddrIndexOutPoint::from((type_index, outpoint)));
            }
        }
    }
}
