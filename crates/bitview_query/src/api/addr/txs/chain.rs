use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::TypeIndex;
use bitview_primitives::{Address, AddressBytes, BlockHash, OutputType, TxIndex, TxStatus, Txid};
use vecdb::ReadMode;

use super::PreparedAddrTxs;
use crate::{
    Error, Query, ReadPin, Result,
    api::{
        addr::parse_addr,
        block::{PreparedConfirmedTxs, txs::PreResolvedStatuses},
    },
};

/// A confirmed address transaction page resolved against one best-chain view.
pub struct ResolvedAddrChainTxs {
    guard: Option<SafeLengths>,
    txindices: Vec<TxIndex>,
    /// The newest block holding one of them.
    activity_anchor: Option<BlockHash>,
    settled: bool,
    prefetched_statuses: Option<Vec<TxStatus>>,
    queried_addr: Option<(OutputType, TypeIndex, AddressBytes)>,
}

impl ResolvedAddrChainTxs {
    /// Whether the page continues from a transaction of the address below the reorg window:
    /// everything before it is fixed. (A first page grows with the next transaction.)
    #[inline]
    pub const fn is_settled(&self) -> bool {
        self.settled
    }

    /// The newest block holding one of the page's transactions. An empty page has none, and the
    /// tip would not do: once a pending cursor confirms, its page's newest transaction can be in
    /// that same block.
    #[inline]
    pub const fn activity_anchor(&self) -> Option<BlockHash> {
        self.activity_anchor
    }
}

/// Cursor state handed into [`Query::resolve_addr_chain_txs_with_cursor`].
pub(super) enum ChainCursor {
    /// No `after_txid` filter (first page).
    None,
    /// `after_txid` was given, and its verified position in this address's history is
    /// `Option<TxIndex>` (`None` means outside this address's history -> empty page).
    Resolved(Option<TxIndex>),
}

impl Query {
    /// Where the confirmed `after_txid` lies: its index and whether it is in the history of
    /// `found_addr`; `None` when it isn't confirmed.
    pub(super) fn confirmed_cursor(
        &self,
        found_addr: Option<(OutputType, TypeIndex)>,
        after_txid: &Txid,
        pin: &SafeLengths,
    ) -> Result<Option<(TxIndex, bool)>> {
        let tx_index = match self.resolve_tx_index_bounded(after_txid, pin) {
            Ok(tx_index) => tx_index,
            Err(Error::UnknownTxid) => return Ok(None),
            Err(error) => return Err(error),
        };
        let has_tx = match found_addr {
            Some((output_type, type_index)) => {
                self.indexer().stores().addr_has_tx(output_type, type_index, tx_index)?
            }
            None => false,
        };
        Ok(Some((tx_index, has_tx)))
    }

    /// Resolve an address page once before body loading. A never-confirmed address has an
    /// empty page. When `want_body` is true (non-`HEAD` and no `If-None-Match`), overlaps the
    /// anchor `blockhash` lookup with Wave-1 `TxRow` + status prefetches.
    pub fn resolve_addr_chain_txs(
        &self,
        addr: &Address,
        after_txid: Option<Txid>,
        limit: usize,
        want_body: bool,
    ) -> Result<ResolvedAddrChainTxs> {
        let bytes = parse_addr(addr)?;
        let pin = self.pin_safe_lengths()?;
        // An address never confirmed has an empty page, whatever it continues from.
        let found_addr = self.find_addr_bytes(&bytes, &pin, ReadMode::Blocking)?;
        let Some((_, type_index)) = found_addr else {
            return Ok(ResolvedAddrChainTxs {
                guard: Some(pin.into_inner()),
                txindices: Vec::new(),
                activity_anchor: None,
                settled: false,
                prefetched_statuses: None,
                queried_addr: None,
            });
        };
        let cursor = match after_txid {
            None => ChainCursor::None,
            Some(txid) => ChainCursor::Resolved(
                self.confirmed_cursor(found_addr, &txid, &pin)?
                    .and_then(|(tx_index, has_tx)| has_tx.then_some(tx_index)),
            ),
        };
        let mut resolved = self.resolve_addr_chain_txs_with_cursor(
            type_index,
            bytes,
            cursor,
            limit,
            want_body,
            &pin,
        )?;
        resolved.guard = Some(pin.into_inner());
        Ok(resolved)
    }

    /// Loads and validates a resolved confirmed page under its read pin, then drops the pin so
    /// formatting or streaming holds no storage guard.
    pub fn prepare_addr_chain_txs(
        &self,
        mut resolved: ResolvedAddrChainTxs,
    ) -> Result<PreparedAddrTxs> {
        let pin = match resolved.guard.take() {
            Some(guard) => self.read_pin(guard),
            None => self.pin_safe_lengths()?,
        };
        let confirmed = self.prepare_addr_txs_chain_pinned(resolved, &pin)?;
        drop(pin);
        Ok(PreparedAddrTxs::new(Vec::new(), confirmed))
    }

    /// The confirmed transactions of an address `pin` holds, oldest first: those before
    /// `before`, or all of them.
    pub(crate) fn addr_tx_history(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
        before: Option<TxIndex>,
        pin: &SafeLengths,
    ) -> Result<impl DoubleEndedIterator<Item = bitview_error::Result<TxIndex>> + '_> {
        debug_assert!(
            type_index < pin.lengths().to_type_index(output_type),
            "a found address is published"
        );
        Ok(self.indexer().stores().addr_tx_indexes_before(
            output_type,
            type_index,
            before.unwrap_or(pin.lengths().tx_index),
        )?)
    }

    pub(super) fn resolve_addr_chain_txs_with_cursor(
        &self,
        type_index: TypeIndex,
        addr_bytes: AddressBytes,
        cursor: ChainCursor,
        limit: usize,
        want_body: bool,
        pin: &ReadPin,
    ) -> Result<ResolvedAddrChainTxs> {
        let output_type = OutputType::from(&addr_bytes);
        let published = pin.lengths();
        let (before, settled) = match cursor {
            ChainCursor::None => (None, false),
            ChainCursor::Resolved(Some(tx_index)) => (
                Some(tx_index),
                published.is_settled(self.confirmed_status_height_bounded(tx_index, published)?),
            ),
            // A cursor outside the history has nothing before it, as Esplora pages.
            ChainCursor::Resolved(None) => (Some(TxIndex::ZERO), false),
        };
        let txindices = if limit == 0 || before == Some(TxIndex::ZERO) {
            Vec::new()
        } else {
            self.addr_tx_history(output_type, type_index, before, pin)?
                .rev()
                .take(limit)
                .collect::<bitview_error::Result<Vec<_>>>()?
        };

        let (activity_anchor, prefetched_statuses) = if txindices.is_empty() {
            (None, None)
        } else if want_body {
            let (statuses, hash) = self.prefetch_tx_rows_and_statuses(&txindices, published)?;
            (Some(hash), Some(statuses))
        } else {
            let height = self.confirmed_status_height_bounded(txindices[0], published)?;
            let hash = self.block_hash_by_height(height, pin)?;
            (Some(hash), None)
        };

        Ok(ResolvedAddrChainTxs {
            guard: None,
            txindices,
            activity_anchor,
            settled,
            prefetched_statuses,
            queried_addr: Some((output_type, type_index, addr_bytes)),
        })
    }

    pub(super) fn prepare_addr_txs_chain_pinned(
        &self,
        resolved: ResolvedAddrChainTxs,
        guard: &ReadPin,
    ) -> Result<Option<PreparedConfirmedTxs>> {
        let statuses = match resolved.prefetched_statuses {
            Some(statuses) => PreResolvedStatuses::Sorted(statuses),
            None => PreResolvedStatuses::Fetch,
        };
        let queried_addr = resolved
            .queried_addr
            .as_ref()
            .map(|(ot, ti, bytes)| (*ot, *ti, bytes));
        self.prepare_confirmed_txs_with_statuses(&resolved.txindices, statuses, queried_addr, guard)
    }
}
