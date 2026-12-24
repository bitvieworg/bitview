use bitview_api::AddressTxBrief;
use bitview_primitives::{Address, Transaction};

use super::{ResolvedAddrTxs, look_alikes::mark_look_alikes};
use crate::{
    Query, Result,
    api::addr::{changes::waiting_change, parse_addr},
};

impl Query {
    /// The page's transactions, in its order, each with what it did to the balance of `addr` and the
    /// look-alikes it names: all read under the page's one pin, the waiting ones as it captured them.
    pub fn addr_txs_brief(&self, addr: &Address, resolved: ResolvedAddrTxs) -> Result<Vec<AddressTxBrief>> {
        let bytes = parse_addr(addr)?;
        let ResolvedAddrTxs { guard, mempool, chain } = resolved;
        let mut txs: Vec<_> = (mempool.iter())
            .map(|waiting| AddressTxBrief {
                txid: waiting.tx.txid,
                height: None,
                time: None,
                value: waiting_change(&waiting.tx, &bytes),
                look_alikes: Vec::new(),
            })
            .collect();
        let mut confirmed = None;
        if let Some(chain) = chain {
            let pin = self.read_pin(guard);
            txs.extend(self.addr_txs_summary_pinned(&chain, &pin)?.into_iter().map(|tx| AddressTxBrief {
                txid: tx.txid,
                height: Some(tx.height),
                time: Some(tx.time),
                value: Some(tx.value),
                look_alikes: Vec::new(),
            }));
            confirmed = self.prepare_addr_txs_chain_pinned(chain, &pin)?;
        }

        let waiting = mempool.iter().map(|waiting| {
            let Transaction { input, output, .. } = &*waiting.tx;
            let spent = input.iter().filter_map(|input| input.prevout.as_ref());
            spent.chain(output).map(|out| out.script_pubkey.as_script()).collect()
        });
        let confirmed = confirmed.iter().flat_map(|page| (0..page.len()).map(|pos| page.scripts(pos).collect()));
        mark_look_alikes(&Address::try_from(&bytes)?, &mut txs, waiting.chain(confirmed));
        Ok(txs)
    }
}
