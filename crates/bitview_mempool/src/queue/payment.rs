//! What the queue tells of a payment, read when it comes: behind the seventh block once, before it anew each step until
//! it's told.

use std::{collections::HashSet, sync::Arc};

use bitview_primitives::{AddressBytes, FeeRate, Height, OutputType, Sats, SentLeast, Timestamp, Transaction, TxOut, Txid, VSize};

use super::{
    signed::{Person, Signer, signers},
    tx_kind::TxKind,
};

/// What is told of a payment beside its signers.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Facts {
    pub vsize: VSize,
    pub fee: Sats,
    pub sent_least: Sats,
    pub all_to_one_address: bool,
    pub minute: u32,
    pub kind: u8,
    pub tx_kind: TxKind,
    /// Whether somebody signed, and all by their address's Taproot key alone.
    pub taproot_key_only: bool,
    /// The last digit of its ID.
    pub look: u8,
}

pub struct Payment {
    /// Another body, another payment: what it spends became known, or its ID came back with another witness.
    pub tx: Arc<Transaction>,
    first_seen: Timestamp,
    pub facts: Facts,
    /// Each who signed, once, in the payment's own order.
    pub people: Box<[Person]>,
    pub signers: Box<[Signer]>,
}

impl Payment {
    /// `tip` is the last block.
    pub fn read(tx: &Arc<Transaction>, first_seen: Timestamp, tip: Height) -> Self {
        let (people, signers) = signers(tx);
        let SentLeast { sats, all_to_one_address } = sent_least(tx);
        let facts = Facts {
            vsize: tx.vsize(),
            fee: tx.fee,
            sent_least: sats,
            all_to_one_address,
            minute: *first_seen / 60,
            kind: kind(tx),
            tx_kind: TxKind::of(tx, tip + 1_u32),
            taproot_key_only: !signers.is_empty() && signers.iter().all(|signer| signer.key_only),
            look: tx.txid[0] & 0xf,
        };
        Self { tx: tx.clone(), first_seen, facts, people: people.into(), signers: signers.into() }
    }

    /// A pile of payments that starts with this one, told as a payment of the first who signed it.
    pub fn pile(&self) -> Self {
        let first = self.signers.iter().filter(|signer| signer.who == 0).cloned();
        let (facts, person) = self.alike();
        Self { tx: self.tx.clone(), first_seen: self.first_seen, facts, people: person.into_iter().collect(), signers: first.collect() }
    }

    /// What payments of one pile have in common.
    pub fn alike(&self) -> (Facts, Option<Person>) {
        let Facts { vsize, fee, kind, tx_kind, look, .. } = self.facts;
        let untold = Facts { sent_least: Sats::ZERO, all_to_one_address: false, minute: 0, taproot_key_only: false, vsize, fee, kind, tx_kind, look };
        (untold, self.people.first().copied())
    }

    /// When it came, among all: nothing else came at the same moment with the same ID.
    pub fn came(&self) -> (Timestamp, Txid) {
        (self.first_seen, self.tx.txid)
    }

    /// The address somebody signed for, whole.
    pub fn address(&self, signer: &Signer) -> AddressBytes {
        let prevout = self.tx.input[signer.input as usize].prevout.as_ref();
        prevout.and_then(TxOut::addr_bytes).expect("its hash was taken")
    }

    /// The rate it is packed by in sats for 1,000 vB, or 0 where that is its own fee over its size. (Over 4 million sats
    /// a vB: told as that.)
    pub fn rate(&self, packed_by: FeeRate) -> u32 {
        if packed_by == FeeRate::from((self.tx.fee, self.tx.weight)) {
            return 0;
        }
        packed_by.milli().try_into().unwrap_or(u32::MAX)
    }
}

fn sent_least(tx: &Transaction) -> SentLeast {
    let spent: HashSet<_> =
        tx.input.iter().filter_map(|txin| txin.prevout.as_ref()).map(|prevout| &prevout.script_pubkey).collect();
    let (back, mut others): (Vec<_>, Vec<_>) = tx
        .output
        .iter()
        .filter(|out| !out.script_pubkey.is_op_return())
        .map(|out| (&out.script_pubkey, out.value))
        .partition(|(script, _)| spent.contains(script));
    SentLeast::new(&mut others, back.into_iter().map(|(_, value)| value).sum())
}

/// The kind of address most of its coins come from, by number, and of two the one that comes first.
fn kind(tx: &Transaction) -> u8 {
    let mut coins = [0u32; 7];
    let kinds = || {
        tx.input.iter().filter_map(|txin| txin.prevout.as_ref()).map(|prevout| match prevout.output_type() {
            OutputType::P2PKH => 0,
            OutputType::P2SH => 1,
            OutputType::P2WPKH => 2,
            OutputType::P2WSH => 3,
            OutputType::P2TR => 4,
            OutputType::P2PK33 | OutputType::P2PK65 | OutputType::P2MS => 6,
            _ => 5,
        })
    };
    kinds().for_each(|kind| coins[kind] += 1);
    let most = coins.iter().max();
    kinds().find(|&kind| Some(&coins[kind]) == most).unwrap_or(5) as u8
}
