use bitcoin::Script;
use bitview_api::AddressTxBrief;
use bitview_primitives::Address;

use super::{ResolvedAddrTxs, look_alikes::mark_look_alikes};
use crate::{
    Query, Result,
    api::addr::{
        changes::{replaced, sats, waiting_change},
        parse_addr,
    },
};

impl Query {
    /// The page's transactions, in its order, each with what it did to the balance of `addr` and the
    /// look-alikes it names: loaded once, as the whole page is. (The summary sums from the columns
    /// instead: it may hold 5,000.)
    pub fn addr_txs_brief(&self, addr: &Address, resolved: ResolvedAddrTxs) -> Result<Vec<AddressTxBrief>> {
        let bytes = parse_addr(addr)?;
        let ResolvedAddrTxs { guard, mempool, chain } = resolved;
        let confirmed = match chain {
            Some(chain) => self.prepare_addr_txs_chain_pinned(chain, &self.read_pin(guard))?,
            None => None,
        };

        let own = bytes.to_script_pubkey();
        let mut txs = Vec::new();
        // Those each transaction spends and pays.
        let mut scripts: Vec<Vec<&Script>> = Vec::new();
        for waiting in &mempool {
            let tx = &waiting.tx;
            let value = waiting_change(tx, &bytes);
            let spent = tx.input.iter().filter_map(|input| input.prevout.as_ref());
            let spent = spent.map(|out| (out.script_pubkey.as_script(), -sats(out.value)));
            let paid = tx.output.iter().map(|out| (out.script_pubkey.as_script(), sats(out.value)));
            let moves: Vec<_> = spent.chain(paid).collect();
            txs.push(AddressTxBrief {
                txid: tx.txid,
                height: None,
                time: None,
                value,
                paid_itself: value.is_some() && paid_itself(&own, &moves),
                look_alikes: Vec::new(),
            });
            scripts.push(moves.into_iter().map(|(script, _)| script).collect());
        }
        for tx in confirmed.iter().flat_map(|page| (0..page.len()).map(|pos| page.payment(pos))) {
            let of_own = tx.moves.iter().filter(|(script, _)| *script == own.as_script());
            txs.push(AddressTxBrief {
                txid: tx.txid,
                height: tx.status.block_height,
                time: tx.status.block_time,
                value: Some(of_own.map(|(_, sats)| sats).sum::<i64>() - replaced(tx.index)),
                paid_itself: paid_itself(&own, &tx.moves),
                look_alikes: Vec::new(),
            });
            scripts.push(tx.moves.into_iter().map(|(script, _)| script).collect());
        }
        mark_look_alikes(&Address::try_from(&bytes)?, &mut txs, scripts);
        Ok(txs)
    }
}

/// Whether a transaction spends something, and only from `own`, and pays nothing to another script. `moves` are what it
/// spends, negative, and what it pays. (A miner's payment spends nothing, and an `OP_RETURN` output mostly holds 0.)
fn paid_itself(own: &Script, moves: &[(&Script, i64)]) -> bool {
    moves.iter().any(|(_, sats)| *sats < 0) && moves.iter().all(|(script, sats)| *sats == 0 || *script == own)
}
