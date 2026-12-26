use crate::{Amount, BlockDiff, util::invalid};
use std::io::Result;

#[derive(Clone, Debug, Default)]
pub struct State {
    sats: Vec<u64>,
    counts: Vec<u32>,
    hash: [u8; 32],
    total: Amount,
}
impl State {
    pub(crate) fn new(sats: Vec<u64>, counts: Vec<u32>, hash: [u8; 32]) -> Result<Self> {
        debug_assert_eq!(sats.len(), counts.len());
        let mut state = Self {
            sats,
            counts,
            hash,
            total: Amount::default(),
        };
        let mut total = Amount::default();
        for amount in state.amounts() {
            if amount.count == 0 && amount.sats != 0 {
                return Err(invalid("supply without outputs"));
            }
            total = total.checked_add(amount)?;
        }
        state.total = total;
        Ok(state)
    }
    pub fn len(&self) -> usize {
        self.sats.len()
    }
    pub fn is_empty(&self) -> bool {
        self.sats.is_empty()
    }
    pub fn sats(&self) -> &[u64] {
        &self.sats
    }
    pub fn counts(&self) -> &[u32] {
        &self.counts
    }
    pub fn amount(&self, origin: usize) -> Amount {
        Amount {
            sats: self.sats[origin],
            count: u64::from(self.counts[origin]),
        }
    }
    pub fn amounts(&self) -> impl ExactSizeIterator<Item = Amount> + '_ {
        self.sats
            .iter()
            .zip(&self.counts)
            .map(|(&sats, &count)| Amount {
                sats,
                count: u64::from(count),
            })
    }
    pub fn hash(&self) -> [u8; 32] {
        self.hash
    }
    /// Every origin's amounts summed.
    pub fn total(&self) -> Amount {
        self.total
    }
    /// A copy with room for `len` blocks, so that pushing them doesn't copy it again.
    pub(crate) fn grown(&self, len: usize) -> Self {
        let mut grown = Self {
            sats: Vec::with_capacity(len),
            counts: Vec::with_capacity(len),
            ..*self
        };
        grown.sats.extend_from_slice(&self.sats);
        grown.counts.extend_from_slice(&self.counts);
        grown
    }
    pub(crate) fn into_columns(self) -> (Vec<u64>, Vec<u32>) {
        (self.sats, self.counts)
    }
    /// Applies one block of the validated producer chain: its rows were checked when produced.
    pub(crate) fn apply(&mut self, diff: &BlockDiff) {
        debug_assert_eq!(
            diff.removed()
                .fold(Amount::default(), |sum, (_, removed)| sum + removed),
            diff.removed_total,
            "origin total mismatch"
        );
        debug_assert!(u32::try_from(diff.created.count).is_ok());
        self.sats.push(diff.created.sats);
        self.counts.push(diff.created.count as u32);
        for (origin, removed) in diff.removed() {
            debug_assert!(removed.count != 0, "removal without outputs");
            debug_assert!(u32::try_from(removed.count).is_ok());
            let origin = origin as usize;
            self.sats[origin] -= removed.sats;
            self.counts[origin] -= removed.count as u32;
            debug_assert!(
                self.counts[origin] != 0 || self.sats[origin] == 0,
                "remaining sats without outputs"
            );
        }
        self.hash = diff.hash;
        self.total = self.total + diff.created - diff.removed_total;
    }
}
