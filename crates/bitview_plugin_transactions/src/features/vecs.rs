use bitview_primitives::leads;
use bitview_plugin_indexer::FlagView;
use bitview_primitives::{Count, ExpectedCount};
use bitview_traversable::Traversable;
use bitview_vecs::PerBlockCumulativeRolling;
use vecdb::{Rw, StorageMode};

use crate::flagged::{Flagged, TxCount};

type Windowed<M> = TxCount<M>;

/// Transaction features: each one's per-transaction flag beside its per-block count, with its
/// cumulative and window sums and its share of all transactions.
#[derive(Traversable)]
pub struct Vecs<M: StorageMode = Rw> {
    #[traversable(flatten)]
    pub shapes: Shapes<M>,
    /// The sum over transactions of one over their inputs factorial times their outputs
    /// factorial: how many would have BIP-69's order by chance, their outputs taken as distinct
    /// (inputs always are). Identical outputs, the same value to the same script, sort in more
    /// orders, so a transaction with some is undercounted; one with over 20 inputs or outputs
    /// adds nothing, its chance below 1 in 21! (5 × 10^19).
    #[traversable(lead = "BIP-69 order by chance: how many transactions would have their inputs and outputs in that order without anyone sorting them.")]
    pub bip69_expected_by_chance: PerBlockCumulativeRolling<ExpectedCount, M>,
    // By the locking scripts transactions create or spend.
    #[traversable(lead = "Transactions by address type: those that make or spend at least one output with this kind of lock.")]
    #[traversable(group = Written)]
    pub scripts: Scripts<M>,
    // By their signatures' hash types, and the Taproot annex.
    #[traversable(lead = "Transactions by signature: what the signatures in them commit to.")]
    #[traversable(group = Written)]
    pub signatures: Signatures<M>,
    /// Non-coinbase transactions using SegWit serialization.
    #[traversable(
        lead = "SegWit transactions: ones whose signatures stand apart from the rest, where they take less room.",
        also("segwit_tx_share", "Also called SegWit adoption.")
    )]
    #[traversable(group = Written)]
    pub segwit: Windowed<M>,
    /// Transactions with at least one input sequence number below `0xfffffffe`, the explicit opt-in RBF signal
    /// defined by BIP 125. This is a mechanical sequence signal: it does not prove the transaction was replaceable or
    /// replaced, does not include inherited signaling, and does not account for full-RBF policy. A coinbase
    /// with such a sequence number is counted too, though nobody can replace it.
    #[traversable(
        client = "TransactionsFlagged",
        lead = leads::RBF_TRANSACTIONS
    )]
    pub rbf_signaling: Flagged<FlagView, Windowed<M>>,
    /// Non-coinbase transactions with at least one output below the type-specific dust threshold: 672 sats for
    /// P2PK65, 576 for P2PK33, 546 for P2PKH, 540 for P2SH, 294 for P2WPKH, 330 for P2WSH or P2TR, 240 for P2A, and
    /// 471 for an empty script. P2MS and unknown scripts use their computed minimal non-dust value; unspendable outputs
    /// (OP_RETURN, or a script over 10,000 bytes) are excluded, as in Core.
    #[traversable(lead = leads::DUST_TRANSACTIONS)]
    #[traversable(group = Unusual)]
    pub dust_output: Flagged<FlagView, Windowed<M>>,
    /// Version-1 transactions tagged as EPOBC colored-coin transfers or issuances: the first
    /// input's sequence number is below 4,096 (bits 12 to 31 zero) and its low six bits are 51
    /// (transfer) or 37 (genesis), the remaining bits giving the padding, as ChromaWay's reference
    /// implementation writes them, and the first input is not a Taproot spend (no EPOBC wallet made
    /// one; small sequence numbers there carry the tag by chance). EPOBC carries no `OP_RETURN`
    /// payload.
    #[traversable(
        client = "TransactionsFlagged",
        lead = leads::EPOBC_TRANSACTIONS
    )]
    #[traversable(group = Unusual)]
    pub epobc: Flagged<FlagView, Windowed<M>>,
    /// Transactions with exactly one input, including the coinbase transaction.
    #[traversable(lead = leads::ONE_INPUT_TRANSACTIONS)]
    pub one_input: Windowed<M>,
    /// Transactions with exactly one output, including the coinbase transaction.
    #[traversable(lead = leads::ONE_OUTPUT_TRANSACTIONS)]
    pub one_output: Windowed<M>,
}

/// Features of the locking scripts a transaction creates or spends.
#[derive(Traversable)]
#[traversable(choice = "Kind of output", opens = p2wpkh)]
pub struct Scripts<M: StorageMode = Rw> {
    /// Transactions that create or, outside coinbase, spend at least one P2PK output: a key of a size
    /// its first byte says, then `OP_CHECKSIG`.
    #[traversable(lead = leads::P2PK_TRANSACTIONS)]
    #[traversable(choice = "P2PK")]
    pub p2pk: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one pay-to-public-key-hash output.
    #[traversable(
        lead = leads::P2PKH_TRANSACTIONS
    )]
    #[traversable(choice = "P2PKH")]
    pub p2pkh: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one output Bitcoin Core reads as bare
    /// multisig.
    #[traversable(lead = leads::P2MS_TRANSACTIONS)]
    #[traversable(choice = "P2MS")]
    pub p2ms: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one pay-to-script-hash output.
    #[traversable(lead = leads::P2SH_TRANSACTIONS)]
    #[traversable(choice = "P2SH")]
    pub p2sh: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one version-0 pay-to-witness-public-key-hash
    /// output.
    #[traversable(lead = leads::P2WPKH_TRANSACTIONS)]
    #[traversable(choice = "P2WPKH")]
    pub p2wpkh: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one version-0 pay-to-witness-script-hash output.
    #[traversable(lead = leads::P2WSH_TRANSACTIONS)]
    #[traversable(choice = "P2WSH")]
    pub p2wsh: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one pay-to-Taproot output.
    #[traversable(lead = leads::P2TR_TRANSACTIONS)]
    #[traversable(choice = "P2TR")]
    pub p2tr: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one pay-to-Anchor output matching `OP_1
    /// PUSHBYTES_2 0x4e73`.
    #[traversable(lead = leads::P2A_TRANSACTIONS)]
    #[traversable(choice = "P2A")]
    pub p2a: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one output with an empty locking script.
    #[traversable(lead = leads::EMPTY_SCRIPT_TRANSACTIONS)]
    #[traversable(choice = "Empty")]
    pub empty_script: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one output not matching another recognized
    /// locking-script type.
    #[traversable(lead = leads::UNKNOWN_SCRIPT_TRANSACTIONS)]
    #[traversable(choice = "Unknown")]
    pub unknown_script: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create or, outside coinbase, spend at least one output locked by a script built to a
    /// hash-based post-quantum scheme (QSB, PQB, PQSB and the Binohash family), recognized by mempool.space's rule
    /// (mempool/mempool#7035): a bare script, made or spent, or one wrapped in P2SH, P2WSH or a Taproot leaf, seen
    /// only once a spend reveals it. A match means the script follows a scheme, not that its coins are safe.
    #[traversable(
        lead = leads::POST_QUANTUM_TRANSACTIONS
    )]
    #[traversable(choice = "post-quantum")]
    pub post_quantum_script: Flagged<FlagView, Windowed<M>>,
    /// Transactions that create an output shaped as a P2PK whose public key is invalid, or one
    /// shaped as a bare multisig containing an invalid or recognized burn public key.
    #[traversable(
        lead = leads::FAKE_PUBKEY_TRANSACTIONS
    )]
    #[traversable(choice = "false key")]
    pub fake_pubkey: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing a consecutive run of P2WSH outputs whose 32-byte programs encode a big-endian two-byte
    /// payload length and the required zero padding in the final program. A payload that fills its programs exactly,
    /// with no padding, counts only if it takes two outputs or more, the last holding at most 10,000 sats.
    #[traversable(lead = leads::FAKE_SCRIPTHASH_TRANSACTIONS)]
    #[traversable(choice = "false script")]
    pub fake_scripthash: Flagged<FlagView, Windowed<M>>,
}

/// Features of a transaction's signatures and witnesses.
#[derive(Traversable)]
#[traversable(choice = "Kind of signature", opens = sighash_all)]
pub struct Signatures<M: StorageMode = Rw> {
    /// Transactions where at least one Taproot input with more than one witness element ends in an annex whose first
    /// byte is `0x50`.
    #[traversable(
        lead = leads::ANNEX_TRANSACTIONS
    )]
    #[traversable(choice = "with an annex")]
    pub annex: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing at least one detected ECDSA or Schnorr signature using the `SIGHASH_ALL` base type,
    /// which commits to every output. `SIGHASH_ANYONECANPAY`, tracked separately, can narrow the input commitment.
    #[traversable(
        lead = leads::SIGHASH_ALL_TRANSACTIONS
    )]
    #[traversable(choice = "SIGHASH_ALL")]
    pub sighash_all: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing at least one detected ECDSA or Schnorr signature using the `SIGHASH_NONE` base type,
    /// which commits to no transaction outputs.
    #[traversable(
        lead = leads::SIGHASH_NONE_TRANSACTIONS
    )]
    #[traversable(choice = "SIGHASH_NONE")]
    pub sighash_none: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing at least one detected ECDSA or Schnorr signature using the `SIGHASH_SINGLE` base type,
    /// which normally commits only to the output at the signing input's position. Legacy signatures without a
    /// corresponding output retain Bitcoin's historical `SIGHASH_SINGLE` bug.
    #[traversable(
        lead = leads::SIGHASH_SINGLE_TRANSACTIONS
    )]
    #[traversable(choice = "SIGHASH_SINGLE")]
    pub sighash_single: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing at least one detected Taproot `SIGHASH_DEFAULT` signature. Taproot's omitted hash-type
    /// byte has the same commitments as `SIGHASH_ALL` without `SIGHASH_ANYONECANPAY`.
    #[traversable(
        lead = leads::SIGHASH_DEFAULT_TRANSACTIONS
    )]
    #[traversable(choice = "SIGHASH_DEFAULT")]
    pub sighash_default: Flagged<FlagView, Windowed<M>>,
    /// Transactions containing at least one detected ECDSA or Schnorr signature with the `SIGHASH_ANYONECANPAY`
    /// modifier, which commits only to the signing input rather than every input. This is independent of ALL, NONE,
    /// and SINGLE.
    #[traversable(
        lead = leads::SIGHASH_ANYONE_CAN_PAY_TRANSACTIONS
    )]
    #[traversable(choice = "ANYONECANPAY")]
    pub sighash_anyone_can_pay: Flagged<FlagView, Windowed<M>>,
}

/// Transactions by their inputs, outputs and their order.
#[derive(Traversable)]
pub struct Shapes<M: StorageMode = Rw> {
    /// Transactions with exactly one input and one output, coinbase included.
    #[traversable(lead = "One input, one output: transactions that spend one coin and make one.")]
    pub one_input_one_output: PerBlockCumulativeRolling<Count, M>,
    /// Transactions with exactly one input and two outputs, coinbase included.
    #[traversable(lead = "One input, two outputs: transactions that spend one coin and make two, often a payment and its change.")]
    pub one_input_two_output: PerBlockCumulativeRolling<Count, M>,
    /// Transactions whose inputs and outputs are in BIP-69's order, those sorted by chance
    /// included.
    #[traversable(lead = "Sorted by the BIP-69 rule: transactions whose inputs and outputs are sorted the way BIP-69 asks, some of them by chance.")]
    pub bip69: PerBlockCumulativeRolling<Count, M>,
}
