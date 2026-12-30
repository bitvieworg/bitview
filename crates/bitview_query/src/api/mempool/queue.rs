//! What the queue's thread asks of the chain, and what its readers ask of it.

use std::{fmt::Display, result::Result as StdResult};

use bitview_api::{MempoolQueuePayment, NumberOrTxid};
use bitview_mempool::{Chain, QueueSince, Said};
use bitview_primitives::{AddrTypeId, AddressBytes, BlockHash, Height, OutputType, TypeIndex};
use vecdb::{ReadMode, ReadableVec};

use crate::{Error, OptionData, Query, Result};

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

    fn said_of(&self, tip: &BlockHash, bytes: &AddressBytes) -> Result<Said> {
        // Once without the lock of the addresses' state, which the chain's writer waits for: what the index has on disk
        // is in memory when it's read again under it.
        let pin = self.pin_safe_lengths()?;
        self.find_addr_bytes(bytes, &pin, ReadMode::Blocking)?;
        drop(pin);
        let (stats, pin) = self.addr_chain(bytes, ReadMode::Blocking)?;
        if pin.tip() != *tip {
            return Err(Error::updating());
        }
        let Some(index) = stats.type_index else { return Ok(Said { number: None, age: 0, coins: 0 }) };
        let blocks = usize::from(pin.lengths().height);
        let since = |last| self.first_address(bytes.into(), Height::from(blocks.saturating_sub(last)));
        let older = AGES.iter().take_while(|last| since(**last).is_none_or(|first| index < first)).count();
        let coins = stats.funded_txo_count - stats.spent_txo_count;
        Ok(Said { number: Some(index), age: 1 + older as u8, coins })
    }

    /// Names each address that a block after `since` pays or spends from, and each that turns another age by `tip`.
    fn changed_since(
        &self,
        since: &BlockHash,
        tip: &BlockHash,
        mut each: impl FnMut(OutputType, TypeIndex),
    ) -> Result<bool> {
        let pin = self.pin_safe_lengths()?;
        if pin.tip() != *tip {
            return Err(Error::updating());
        }
        let since = match self.height_by_hash_at(since, &pin) {
            Err(Error::NotFound(_)) => return Ok(false),
            height => usize::from(height?) + 1,
        };
        let lengths = pin.lengths();
        let blocks = usize::from(lengths.height);
        for height in since..blocks {
            let block = self.block_columns(height.into(), lengths)?;
            block.spent.iter().zip(block.spent_numbers).for_each(|(spent, number)| each(spent.output_type, number));
            block.types.into_iter().zip(block.numbers).for_each(|(kind, number)| each(kind, number));
        }
        for kind in AddrTypeId::ALL.iter().map(|kind| kind.output_type()) {
            for last in AGES {
                let first = |blocks: usize| self.first_address(kind, blocks.saturating_sub(last).into()).data();
                (usize::from(first(since)?)..first(blocks)?.into()).for_each(|number| each(kind, number.into()));
            }
        }
        Ok(true)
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

/// None while the chain stands elsewhere than asked about.
fn unless_updating<T>(answer: Result<T>) -> Result<Option<T>> {
    match answer {
        Err(Error::StateUpdating(_)) => Ok(None),
        answer => answer.map(Some),
    }
}

impl Chain for Query {
    fn tip(&self) -> Option<(Height, BlockHash)> {
        self.tip_block()
    }

    // One at a time, so that the chain's writer, which waits for the same lock, waits for one at most.
    fn address(&self, tip: &BlockHash, address: &AddressBytes) -> StdResult<Option<Said>, impl Display> {
        unless_updating(self.said_of(tip, address))
    }

    fn changed(
        &self,
        since: &BlockHash,
        tip: &BlockHash,
        each: impl FnMut(OutputType, TypeIndex),
    ) -> StdResult<Option<bool>, impl Display> {
        unless_updating(self.changed_since(since, tip, each))
    }
}
