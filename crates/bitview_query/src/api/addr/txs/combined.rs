use bitview_plugin_indexer::SafeLengths;
use bitview_mempool::PublishedTx;
use bitview_primitives::{Address, Txid, tx_json_capacity};
use vecdb::ReadMode;

use super::{ResolvedAddrChainTxs, chain::ChainCursor};
use crate::{
    Error, Query, RepresentationId, Result,
    api::{
        addr::{mempool::page_identity, parse_addr},
        block::PreparedConfirmedTxs,
    },
};

/// An address page's transactions loaded and checked, holding no storage pin, written as JSON
/// a few transactions at a time: the mempool's, then the chain's.
pub struct PreparedAddrTxs {
    mempool: Vec<PublishedTx>,
    confirmed: Option<PreparedConfirmedTxs>,
    /// The next transaction to write; one past the last once `]` is written.
    next: usize,
    estimated_json_bytes: usize,
    largest_tx_json_bytes: usize,
    held_bytes: usize,
}

impl PreparedAddrTxs {
    pub(crate) fn new(mempool: Vec<PublishedTx>, confirmed: Option<PreparedConfirmedTxs>) -> Self {
        let mempool_held: usize = mempool.iter().map(|p| p.tx.total_size).sum();
        let confirmed_held = confirmed
            .as_ref()
            .map_or(0, PreparedConfirmedTxs::working_set_bytes);
        let mut page = Self {
            held_bytes: mempool_held + confirmed_held,
            mempool,
            confirmed,
            next: 0,
            estimated_json_bytes: 2,
            largest_tx_json_bytes: 0,
        };
        for at in 0..page.len() {
            let bytes = page.tx_json_bytes(at);
            page.estimated_json_bytes += bytes + 1;
            page.largest_tx_json_bytes = page.largest_tx_json_bytes.max(bytes);
        }
        page
    }

    /// About how long the page's JSON is: a little more, mostly.
    pub fn estimated_json_bytes(&self) -> usize {
        self.estimated_json_bytes
    }

    /// About how long the JSON of the page's largest transaction is.
    pub fn largest_tx_json_bytes(&self) -> usize {
        self.largest_tx_json_bytes
    }

    fn tx_json_bytes(&self, at: usize) -> usize {
        match (at.checked_sub(self.mempool.len()), &self.confirmed) {
            (None, _) => {
                let tx = &self.mempool[at].tx;
                tx_json_capacity(tx.total_size, tx.input.len(), tx.output.len())
            }
            (Some(pos), Some(confirmed)) => confirmed.tx_json_bytes(pos),
            // `len` counts no chain transaction without a confirmed part.
            (Some(_), None) => 0,
        }
    }

    /// The bytes the page holds in memory until written.
    pub fn held_bytes(&self) -> usize {
        self.held_bytes
    }

    fn len(&self) -> usize {
        self.mempool.len() + self.confirmed.as_ref().map_or(0, PreparedConfirmedTxs::len)
    }

    /// Writes the page's next transactions into `out` until it holds `at_least` bytes or the
    /// page ends: whether any is left to write.
    pub fn write_next(&mut self, out: &mut Vec<u8>, at_least: usize) -> bool {
        let len = self.len();
        if self.next == 0 {
            out.push(b'[');
        }
        while self.next < len {
            if self.next > 0 {
                out.push(b',');
            }
            match (self.next.checked_sub(self.mempool.len()), &self.confirmed) {
                (None, _) => self.mempool[self.next].tx.write_json(out),
                (Some(pos), Some(confirmed)) => confirmed.write_tx(pos, out),
                // `len` counts no chain transaction without a confirmed part.
                (Some(_), None) => {}
            }
            self.next += 1;
            if out.len() >= at_least && self.next < len {
                return true;
            }
        }
        out.push(b']');
        self.next = len + 1;
        false
    }
}

/// One address page with frozen mempool bodies and a guarded confirmed selection.
pub struct ResolvedAddrTxs {
    guard: SafeLengths,
    mempool: Vec<PublishedTx>,
    chain: Option<ResolvedAddrChainTxs>,
}

impl ResolvedAddrTxs {
    /// The confirmed selection is fixed by its activity anchor; the captured mempool bodies by
    /// their digests. Revalidation loads and encodes no transaction body.
    pub fn identity(&self) -> RepresentationId {
        let anchor = self
            .chain
            .as_ref()
            .and_then(ResolvedAddrChainTxs::activity_anchor);
        page_identity(anchor, &self.mempool)
    }

    /// Whether the page is all confirmed and [`ResolvedAddrChainTxs::is_settled`]: one continued
    /// from a confirmed transaction skips the mempool.
    pub fn is_settled(&self) -> bool {
        self.mempool.is_empty()
            && self
                .chain
                .as_ref()
                .is_some_and(ResolvedAddrChainTxs::is_settled)
    }
}

impl Query {
    /// Select both parts against the same indexed chain, `limit` transactions in all: the
    /// mempool's first, the chain's filling the rest, as mempool.space pages. `after_txid`
    /// continues from a mempool or a confirmed transaction (a confirmed one skips the
    /// mempool), one outside the address's history giving an empty page (as Esplora); one
    /// that's neither is `UnknownAfterTxid`. Mempool bodies are immutable shared
    /// values; a prefix pin keeps selected chain rows stable.
    pub fn resolve_addr_txs(
        &self,
        addr: &Address,
        after_txid: Option<Txid>,
        limit: usize,
        want_body: bool,
    ) -> Result<ResolvedAddrTxs> {
        let addr = parse_addr(addr)?;
        let (mempool, guard) = self.mempool_then_pin()?;
        let chain_addr = self.find_addr_bytes(&addr, &guard, ReadMode::Blocking)?;
        let confirmed_cursor = match &after_txid {
            Some(txid) => self.confirmed_cursor(chain_addr, txid, &guard)?,
            None => None,
        };
        let mempool = match (&mempool, confirmed_cursor.is_some()) {
            (Some(mempool), false) => match self.pending_view(Some(mempool), &guard)? {
                Some((mempool, view)) => {
                    if let Some(txid) = &after_txid
                        && !mempool.addr_has_tx(&addr, txid, &view)?
                    {
                        if !mempool.is_pending(txid, &view)? {
                            // One a reorg left in limbo is unknown for the moment only.
                            return Err(if view.in_limbo(txid) {
                                Error::updating()
                            } else {
                                Error::UnknownAfterTxid
                            });
                        }
                        // Another address's pending transaction: nothing after it here, as a
                        // confirmed cursor outside the history has nothing before it.
                        return Ok(ResolvedAddrTxs {
                            guard: guard.into_inner(),
                            mempool: Vec::new(),
                            chain: None,
                        });
                    }
                    mempool.addr_txs(&addr, after_txid.as_ref(), limit, &view)?
                }
                // Nothing pending: as without a mempool.
                None if after_txid.is_some() => return Err(Error::UnknownAfterTxid),
                None => Vec::new(),
            },
            (None, false) if after_txid.is_some() => return Err(Error::UnknownAfterTxid),
            _ => Vec::new(),
        };
        let chain_cursor = match confirmed_cursor {
            Some((tx_index, has_tx)) => ChainCursor::Resolved(has_tx.then_some(tx_index)),
            None => ChainCursor::None,
        };
        let chain_limit = limit - mempool.len();
        let chain = chain_addr
            .map(|(_, type_index)| {
                self.resolve_addr_chain_txs_with_cursor(
                    type_index,
                    addr,
                    chain_cursor,
                    chain_limit,
                    want_body,
                    &guard,
                )
            })
            .transpose()?;
        Ok(ResolvedAddrTxs {
            guard: guard.into_inner(),
            mempool,
            chain,
        })
    }

    /// Loads and validates a resolved address page under its read pin, then drops the pin so
    /// formatting or streaming holds no storage guard.
    pub fn prepare_addr_txs(&self, resolved: ResolvedAddrTxs) -> Result<PreparedAddrTxs> {
        let ResolvedAddrTxs {
            guard,
            mempool,
            chain,
        } = resolved;
        let confirmed = match chain {
            Some(chain) => {
                let pin = self.read_pin(guard);
                self.prepare_addr_txs_chain_pinned(chain, &pin)?
            }
            None => None,
        };
        Ok(PreparedAddrTxs::new(mempool, confirmed))
    }
}
