use std::ops::Range;

use bitview_plugin_indexer::SafeLengths;
use bitview_primitives::TypeIndex;
use bitview_primitives::{Address, AddressBytes, BlockHash, OutputType, TxIndex, Txid};
use vecdb::{ReadMode, ReadableVec, VecIndex};

use super::PreparedAddrTxs;
use crate::{
    Error, OptionData, Query, ReadPin, Result,
    api::{addr::parse_addr, block::PreparedConfirmedTxs},
};

/// A confirmed address transaction page resolved against one best-chain view.
pub struct ResolvedAddrChainTxs {
    guard: Option<SafeLengths>,
    /// Newest first.
    pub(super) txindices: Vec<TxIndex>,
    /// The newest block holding one of them.
    activity_anchor: Option<BlockHash>,
    settled: bool,
    pub(super) queried_addr: Option<(OutputType, TypeIndex, AddressBytes)>,
    /// A full page whose continuation is fixed: how many transactions the next one holds at most.
    next: Option<usize>,
}

/// Where the page after one just answered begins ([`Query::read_ahead`]).
pub struct NextAddrTxs {
    type_index: TypeIndex,
    bytes: AddressBytes,
    after: TxIndex,
    limit: usize,
}

/// The most bytes of transactions a page is read ahead for: a page of a few huge ones waits for
/// its request.
const READ_AHEAD_BYTES: usize = 1 << 20;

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

    /// The page after this one, if this one was itself continued from a transaction: whoever asked
    /// is walking the history, and 7 to 9 in 10 such pages are followed by the next within a minute
    /// (three days of two servers). None after a first page, which 2 to 4 in 10 continue, nor after
    /// the history's end.
    pub fn next(&self) -> Option<NextAddrTxs> {
        let limit = self.next?;
        let after = *self.txindices.last()?;
        let (_, type_index, bytes) = self.queried_addr.clone()?;
        Some(NextAddrTxs { type_index, bytes, after, limit })
    }
}

impl Query {
    /// Where the confirmed `after_txid` lies; `None` when it isn't confirmed.
    pub(in crate::api::addr) fn confirmed_cursor(
        &self,
        after_txid: &Txid,
        pin: &SafeLengths,
    ) -> Result<Option<TxIndex>> {
        match self.resolve_tx_index_bounded(after_txid, pin) {
            Ok(tx_index) => Ok(Some(tx_index)),
            Err(Error::UnknownTxid) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Resolve an address page once before body loading. A never-confirmed address has an
    /// empty page.
    pub fn resolve_addr_chain_txs(
        &self,
        addr: &Address,
        after_txid: Option<Txid>,
        limit: usize,
    ) -> Result<ResolvedAddrChainTxs> {
        // Its latest would be missing, with nothing in the page to say so.
        self.check_present()?;
        let bytes = parse_addr(addr)?;
        let pin = self.pin_safe_lengths()?;
        let found_addr = self.find_addr_bytes(&bytes, &pin, ReadMode::Blocking)?;
        let after = match (found_addr, after_txid) {
            (Some(_), Some(txid)) => self.confirmed_cursor(&txid, &pin)?,
            _ => None,
        };
        let type_index = match found_addr {
            Some((_, type_index)) if after_txid.is_none() || after.is_some() => type_index,
            // An address never confirmed, or a page continued from a transaction that isn't.
            _ => {
                return Ok(ResolvedAddrChainTxs {
                    guard: Some(pin.into_inner()),
                    txindices: Vec::new(),
                    activity_anchor: None,
                    settled: false,
                    queried_addr: None,
                    next: None,
                });
            }
        };
        let mut resolved = self.resolve_addr_chain_txs_with_cursor(
            type_index,
            bytes,
            after,
            limit,
            &pin,
        )?;
        resolved.guard = Some(pin.into_inner());
        Ok(resolved)
    }

    /// The pin `resolved` was selected under, to read its page.
    pub(super) fn page_pin(&self, resolved: &mut ResolvedAddrChainTxs) -> Result<ReadPin> {
        match resolved.guard.take() {
            Some(guard) => Ok(self.read_pin(guard)),
            None => self.pin_safe_lengths(),
        }
    }

    /// Loads and validates a resolved confirmed page under its read pin, then drops the pin so
    /// formatting or streaming holds no storage guard.
    pub fn prepare_addr_chain_txs(
        &self,
        mut resolved: ResolvedAddrChainTxs,
    ) -> Result<PreparedAddrTxs> {
        let pin = self.page_pin(&mut resolved)?;
        let confirmed = self.prepare_addr_txs_chain_pinned(resolved, &pin)?;
        drop(pin);
        Ok(PreparedAddrTxs::new(Vec::new(), confirmed))
    }

    /// The confirmed transactions of an address `pin` holds that lie in `range`, oldest first. To begin costs the same
    /// from either end, whatever its length.
    pub(crate) fn addr_tx_history(
        &self,
        output_type: OutputType,
        type_index: TypeIndex,
        range: Range<TxIndex>,
        pin: &SafeLengths,
    ) -> Result<impl DoubleEndedIterator<Item = bitview_error::Result<TxIndex>> + '_> {
        debug_assert!(
            type_index < pin.lengths().to_type_index(output_type),
            "a found address is published"
        );
        Ok(self.indexer().stores().addr_tx_indexes(output_type, type_index, range)?)
    }

    /// The page of an address `pin` holds: its latest transactions, or those before `after`.
    pub(super) fn resolve_addr_chain_txs_with_cursor(
        &self,
        type_index: TypeIndex,
        addr_bytes: AddressBytes,
        after: Option<TxIndex>,
        limit: usize,
        pin: &ReadPin,
    ) -> Result<ResolvedAddrChainTxs> {
        let output_type = OutputType::from(&addr_bytes);
        let published = pin.lengths();
        let mut history = self
            .addr_tx_history(
                output_type,
                type_index,
                TxIndex::ZERO..after.map_or(published.tx_index, TxIndex::incremented),
                pin,
            )?
            .rev();
        let (txindices, settled) = match after {
            // Read first, it's in the history; one outside has nothing before it, as Esplora pages.
            Some(after) if history.next().transpose()? != Some(after) => (Vec::new(), false),
            _ => (
                history.take(limit).collect::<bitview_error::Result<Vec<_>>>()?,
                match after {
                    Some(after) => published
                        .is_settled(self.confirmed_status_height_bounded(after, published)?),
                    None => false,
                },
            ),
        };

        let activity_anchor = match txindices.first() {
            Some(&newest) => {
                let height = self.confirmed_status_height_bounded(newest, published)?;
                let vecs = self.indexer().vecs();
                // A revalidation needs this hash alone. Only when it isn't in memory, as an old
                // block's may not be, is what the page reads next asked for, to arrive with it.
                if vecs.blocks.blockhash.collect_one_resident_at(height.to_usize()).is_none() {
                    self.prefetch_confirmed_statuses(&self.confirmed_heights(&txindices)?);
                    let rows: Vec<usize> = txindices.iter().map(|tx| tx.to_usize()).collect();
                    vecs.transactions.row.prefetch_all_at(&rows);
                }
                Some(self.block_hash_by_height(height, pin)?)
            }
            None => None,
        };

        Ok(ResolvedAddrChainTxs {
            guard: None,
            next: (settled && txindices.len() == limit).then_some(limit),
            txindices,
            activity_anchor,
            settled,
            queried_addr: Some((output_type, type_index, addr_bytes)),
        })
    }

    /// Reads what the request for `next` will read, for the system to hold in memory by then, and
    /// keeps nothing of it. The page is loaded the one way every page is, so nothing is missed.
    pub fn read_ahead(&self, next: NextAddrTxs) -> Result<()> {
        let NextAddrTxs { type_index, bytes, after, limit } = next;
        let pin = self.pin_safe_lengths()?;
        // Its cursor is looked up by txid.
        let txid = self.indexer().vecs().transactions.txid.collect_one(after).data()?;
        let after = self.confirmed_cursor(&txid, &pin)?.data()?;
        let page =
            self.resolve_addr_chain_txs_with_cursor(type_index, bytes, Some(after), limit, &pin)?;
        if self.confirmed_txs_bytes(&page.txindices, &pin)? <= READ_AHEAD_BYTES {
            self.prepare_addr_txs_chain_pinned(page, &pin)?;
        }
        Ok(())
    }

    pub(super) fn prepare_addr_txs_chain_pinned(
        &self,
        resolved: ResolvedAddrChainTxs,
        guard: &ReadPin,
    ) -> Result<Option<PreparedConfirmedTxs>> {
        let queried_addr = resolved
            .queried_addr
            .as_ref()
            .map(|(ot, ti, bytes)| (*ot, *ti, bytes));
        self.prepare_confirmed_txs(&resolved.txindices, queried_addr, None, guard)
    }
}
