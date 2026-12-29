use std::{collections::HashSet, hash::Hash};

use rustc_hash::FxHashSet;

use crate::Sats;

/// What a transaction's number of inputs and of outputs say of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxShape {
    /// At least five times as many inputs as outputs.
    Consolidation,
    /// At least five times as many outputs as inputs: a payout, unless it is a coinbase.
    BatchPayout,
    /// Five or more of each, neither five times the other: a CoinJoin, if a [`CoinjoinCandidate`] says so too.
    ManyToMany,
    Other,
}

impl TxShape {
    #[inline]
    pub fn of(inputs: usize, outputs: usize) -> Self {
        if inputs >= outputs * 5 {
            Self::Consolidation
        } else if outputs >= inputs * 5 {
            Self::BatchPayout
        } else if inputs >= 5 && outputs >= 5 {
            Self::ManyToMany
        } else {
            Self::Other
        }
    }
}

/// Whether a plain [`TxShape::ManyToMany`] transaction looks like a CoinJoin: no address twice among its inputs and outputs,
/// and at most half as many different amounts as there are of both.
pub struct CoinjoinCandidate<Address> {
    values: FxHashSet<Sats>,
    addresses: HashSet<Address>,
    remaining_values: usize,
}

impl<Address: Eq + Hash> CoinjoinCandidate<Address> {
    /// For a transaction with that many inputs and outputs together.
    pub fn new(inputs_and_outputs: usize) -> Self {
        Self { values: FxHashSet::default(), addresses: HashSet::new(), remaining_values: inputs_and_outputs / 2 }
    }

    /// Starts anew, for another one.
    pub fn clear(&mut self, inputs_and_outputs: usize) {
        self.values.clear();
        self.addresses.clear();
        self.remaining_values = inputs_and_outputs / 2;
    }

    /// Takes an input's or an output's amount, and its address if it has one. Stop at the first rejection: more entries
    /// cannot undo address reuse or bring the distinct-value count back below the candidate's limit.
    pub fn add(&mut self, value: Sats, address: Option<Address>) -> bool {
        if address.is_some_and(|address| !self.addresses.insert(address)) {
            return false;
        }
        // Each zero counts separately, even when other values are repeated.
        if value.is_zero() || self.values.insert(value) {
            if self.remaining_values == 0 {
                return false;
            }
            self.remaining_values -= 1;
        }
        true
    }
}
