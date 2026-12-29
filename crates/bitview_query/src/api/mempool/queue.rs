//! What the queue's thread asks of the chain, and what its readers ask of it.

use std::{fmt::Display, result::Result as StdResult};

use bitview_api::{MempoolQueuePayment, NumberOrTxid};
use bitview_mempool::{Chain, QueueSince};
use bitview_primitives::{AddressBytes, BlockHash, Height, OutputType, TypeIndex};
use vecdb::{ReadMode, ReadableVec};

use crate::{Error, Query, Result};

/// The steps an address's age is told in: how many of the last blocks it is first seen in.
const AGES: [usize; 5] = [6, 144, 4_320, 52_560, 262_800];

impl Query {
    /// What changed in the queue since `since`. `StateUpdating` before it is first read.
    pub fn mempool_queue_since(&self, since: &str) -> Result<QueueSince> {
        let queue = self.mempool_reader()?.queue(since).ok_or_else(|| Error::updating())?;
        Ok(QueueSince::new(queue, since))
    }

    /// A payment of the queue's `version`, by its number there or its ID.
    pub fn mempool_queue_payment(&self, version: &str, payment: NumberOrTxid) -> Result<MempoolQueuePayment> {
        self.mempool_reader()?
            .queue(version)
            .and_then(|queue| queue.payment(version, payment))
            .ok_or_else(|| Error::NotFound("No such payment in this version of the queue, or the version is too old".into()))
    }

    /// How old an address is, as [`MempoolQueueBlock::age`](bitview_api::MempoolQueueBlock::age) tells it, and how many
    /// coins it holds, at `tip`.
    fn age_and_coins(&self, tip: &BlockHash, bytes: &AddressBytes) -> Result<(u8, u32)> {
        // Once without the lock of the addresses' state, which the chain's writer waits for: what the index has on disk
        // is in memory when it's read again under it.
        let pin = self.pin_safe_lengths()?;
        self.find_addr_bytes(bytes, &pin, ReadMode::Blocking)?;
        drop(pin);
        let (stats, pin) = self.addr_chain(bytes, ReadMode::Blocking)?;
        if pin.tip() != *tip {
            return Err(Error::updating());
        }
        let Some(index) = stats.type_index else { return Ok((0, 0)) };
        let blocks = usize::from(pin.lengths().height);
        let since = |last| self.first_address(bytes.into(), Height::from(blocks.saturating_sub(last)));
        let older = AGES.iter().take_while(|last| since(**last).is_none_or(|first| index < first)).count();
        Ok((1 + older as u8, stats.funded_txo_count - stats.spent_txo_count))
    }

    /// The first address of its type that is first seen in the block at `height` or later.
    fn first_address(&self, output_type: OutputType, height: Height) -> Option<TypeIndex> {
        macro_rules! first_address {
            ($(($variant:ident, $field:ident, $length:ident, $index:path, $bytes:path)),+ $(,)?) => {
                match output_type {
                    $(OutputType::$variant => {
                        self.indexer().vecs().addrs.$field.first_index.collect_one(height).map(TypeIndex::from)
                    })+
                    _ => None,
                }
            };
        }
        bitview_primitives::with_address_storage_types!(first_address)
    }
}

impl Chain for Query {
    fn tip(&self) -> Option<(Height, BlockHash)> {
        self.tip_block()
    }

    // One at a time, so that the chain's writer, which waits for the same lock, waits for one at most.
    fn address(&self, tip: &BlockHash, address: &AddressBytes) -> StdResult<Option<(u8, u32)>, impl Display> {
        match self.age_and_coins(tip, address) {
            Err(Error::StateUpdating(_)) => Ok(None),
            answer => answer.map(Some),
        }
    }
}
