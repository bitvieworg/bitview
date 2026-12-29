//! How a step asks the chain about addresses: for a while only, as the next step waits for it.

use std::{
    mem,
    time::{Duration, Instant},
};

use bitview_primitives::{AddressBytes, BlockHash, OutputType};
use tracing::warn;

use super::{Chain, Said};

/// From the first question on, as only reading the payments before it can take longer. Under [`super::EVERY`], with room
/// for the rest of a step.
const LONGEST: Duration = Duration::from_secs(4);

pub struct Asking<'a, C> {
    pub chain: &'a C,
    pub tip: BlockHash,
    /// Set by the first question.
    until: Option<Instant>,
    /// Whether the chain stands at another tip by now.
    pub moved: bool,
    /// Whether a question came when the time was over.
    pub late: bool,
    /// Whether the log says already that an address can't be read.
    warned: bool,
}

impl<'a, C: Chain> Asking<'a, C> {
    pub fn new(chain: &'a C, tip: BlockHash) -> Self {
        Self { chain, tip, until: None, moved: false, late: false, warned: false }
    }

    /// None once the time is over or the chain stands elsewhere. One that can't be read holds nobody up: it counts as not
    /// known until the next block, and the log says so.
    pub fn of(&mut self, address: &AddressBytes) -> Option<Said> {
        let now = Instant::now();
        self.late |= now >= *self.until.get_or_insert(now + LONGEST);
        if self.moved || self.late {
            return None;
        }
        let said = self.chain.address(&self.tip, address).unwrap_or_else(|error| {
            if !mem::replace(&mut self.warned, true) {
                warn!(%error, kind = %OutputType::from(address), "mempool queue: an address can't be read");
            }
            Some(Said::UNKNOWN)
        });
        self.moved = said.is_none();
        said
    }
}
