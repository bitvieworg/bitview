use bitview_primitives::{AddrHash, ByAddrType, TypeIndex};

use super::{AddrIndexOutPoint, AddrIndexTxIndex, Utxos, deferred_h2i::DeferredH2iSpool};
use bitview_store::Store;
use bitview_primitives::{TxIndex, TxidPrefix, Unit};

pub struct TransactionStoresMut<'a> {
    pub addr_hashes: &'a mut ByAddrType<Store<AddrHash, TypeIndex>>,
    pub h2i_spool: Option<&'a mut DeferredH2iSpool>,
    pub addr_tx_indexes: Option<&'a mut ByAddrType<Store<AddrIndexTxIndex, Unit>>>,
    pub addr_unspent_outpoints: Option<&'a mut ByAddrType<Store<AddrIndexOutPoint, Unit>>>,
    pub txid_prefixes: Option<&'a mut Store<TxidPrefix, TxIndex>>,
    pub utxos: &'a mut Utxos,
}
