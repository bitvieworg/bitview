use bitview_primitives::{Height, Sats, Txid, VSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One step of the queue: what happened since the one before to the payments waiting in the next seven blocks, and to
/// those who signed them. `GET /api/mempool/queue` answers with one, from nothing; `GET /api/mempool/queue/diff/{since}`
/// with all after yours.
///
/// Hold two lists: the payments, block by block, and the people, each numbered from 0, in the order the payments first
/// name them. A person is a key that signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that
/// address instead: so two keys can be one person, and one key several. Take a step in this order:
/// 1. Without `from`, start with both lists empty.
/// 2. For each of `found` whose second number is 1, every payment outside block 1 moves up a block. Then `gone` leave and
///    `moved` stand in another block, by the numbers you hold.
/// 3. Put the payments of each block in the order of the numbers you hold, those that moved there among them: one from a
///    nearer block stands before those already there. Behind them add the new ones of each of `blocks`, and number both
///    lists again: a person whom no payment names any more is gone.
/// 4. Set `rate`, `at`, `age` and `coins`, by the new numbers.
///
/// A list with nothing in it is left out, and so is a column of zeros. Pass over names you don't know: more may come.
///
/// All who wait behind the seventh block come in steps of the same kind, for whoever asks with `behind` as `since`. There
/// each payment of the lists is a pile: all by the same first signer, with the same `vsize`, `fee`, `kind`, `tx_kind` and
/// `look`, with how many `more` than one. `more` stands where `rate` does, in `sum` too, and nothing else is told of a
/// pile. Its one block is all that is behind the seventh.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct MempoolQueueStep {
    /// The step this one follows. Left out: it starts from nothing and replaces all you hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,

    /// This step's name: the next `since`, and the version its numbers are asked with.
    pub to: String,

    /// The blocks found, oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub found: Vec<MempoolQueueFound>,

    /// Heights whose blocks count no more, as another branch replaced them. Their payments wait again, as new ones.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub undone: Vec<Height>,

    /// The payments that left: with the block of that height, or 0 for good (replaced, dropped, or changed and told anew),
    /// or -1 further back than the seventh block. Of piles, those with nothing left in them, all with 0.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub gone: MempoolQueueChanges,

    /// The payments that stand in another block, and which, from 0.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub moved: MempoolQueueChanges,

    /// The payments whose `rate` changed.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub rate: MempoolQueueChanges,

    /// The piles that grew or shrank, and how many more payments than one are now in each.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub more: MempoolQueueChanges,

    /// The people who stand at another payment, by its number, than the last that named them: they stand at the newest
    /// they signed.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub at: MempoolQueueChanges,

    /// The people whose `age` changed. After a block with more to look up than fits in 4 seconds, some stay as they were for
    /// a step or more, and their `coins` too.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub age: MempoolQueueChanges,

    /// The people whose `coins` changed.
    #[serde(skip_serializing_if = "MempoolQueueChanges::is_empty")]
    pub coins: MempoolQueueChanges,

    /// How many payments wait behind the seventh block in all, and their virtual size.
    pub rest: (u32, VSize),

    /// One number over both lists as they now are, to check yours by: start at 1, and for each number `n` below, in turn,
    /// `h = (h ^ n) * 0x9e3779b1`, then `h ^= h >>> 15`, in 32 bits. For each payment: its block, `vsize`, `fee`, the fee
    /// over 2^32, `rate`, `sent_least`, the same over 2^32, `all_to_one_address`, `first_seen`, `kind`,
    /// `taproot_key_only`, `look`, how many signed it, and each one's number. Then for each person: `face`, `age`, `coins`
    /// and the number of the payment they stand at. `tx_kind` isn't in it.
    pub sum: u32,

    /// What is new in each of the next blocks, the next one first.
    pub blocks: Vec<MempoolQueueBlock>,
}

/// A block found: its height; 1 if it took more than half of block 1, else 0; and how many payments it took that never
/// waited here.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct MempoolQueueFound(pub Height, pub u8, pub u32);

/// Who changed, and to what: two rows of the same length. The first has their numbers, each as the step from the one
/// before, the second what is now true of each.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MempoolQueueChanges(pub Vec<u32>, pub Vec<i64>);

impl MempoolQueueChanges {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What is new in one of the next blocks: a column a fact, a value a payment. Then the people who signed, one after
/// another over all these payments, and a value for each who is new.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct MempoolQueueBlock {
    /// Weight over 4, rounded up.
    #[serde(skip_serializing_if = "zeros")]
    pub vsize: Vec<VSize>,

    /// Sats.
    #[serde(skip_serializing_if = "zeros")]
    pub fee: Vec<Sats>,

    /// Sats for 1,000 vB, where the payment is packed by another rate than its own fee over its size, as one that spends
    /// from it pays for both. 0 where it isn't.
    #[serde(skip_serializing_if = "zeros")]
    pub rate: Vec<u32>,

    /// Behind the seventh block: how many more payments than one are in the pile.
    #[serde(skip_serializing_if = "zeros")]
    pub more: Vec<u32>,

    /// The sats it sends to others at least. What goes back to an address it spends from doesn't count; and where at most a
    /// hundredth of all does and several addresses get something, the largest share doesn't either, as it may be change.
    #[serde(skip_serializing_if = "zeros")]
    pub sent_least: Vec<Sats>,

    /// 1 where one address gets all that doesn't go back, else 0.
    #[serde(skip_serializing_if = "zeros")]
    pub all_to_one_address: Vec<u8>,

    /// The minute this server's node first saw it (Unix time over 60), each as the step from the one before.
    #[serde(skip_serializing_if = "zeros")]
    pub first_seen: Vec<i64>,

    /// The kind of address most of its coins come from, by number: 0 `1…`, 1 `3…`, 2 `bc1q…`, 3 a long `bc1q…`, 4 `bc1p…`,
    /// 5 none of these, 6 keys without an address.
    #[serde(skip_serializing_if = "zeros")]
    pub kind: Vec<u8>,

    /// What the payment is, by number, the first of these that fits: 5 a token, as one of its `OP_RETURN` outputs is Runes,
    /// Omni, Open Assets, Colu or CoinSpark; 6 a token written as an inscription, as BRC-20's are, if any of its
    /// inscriptions is one; or else its first inscription, whose sender declares it 7 a picture, 8 text, 9 sound, 10 video,
    /// or 11 anything else, a page, a script, an unknown or a broken type; 4 other data in an `OP_RETURN` output; 3 a
    /// CoinJoin by its looks; 2 a consolidation, at least five times as many inputs as outputs; 1 a batch payout, the
    /// reverse; 0 none of these. An inscription or a CoinJoin isn't seen before the coins it spends are known. The type is
    /// what the sender declares, not what the inscription holds, and whether a token's own ledger accepts the payment isn't
    /// known here. Once it's in a block, `GET /api/txs/day/{date}` and the series go by the same rules, but neither tells
    /// one inscription from another, and the series count an inscription, an `OP_RETURN`, a consolidation or a batch payout
    /// whatever else the payment is.
    #[serde(skip_serializing_if = "zeros")]
    pub tx_kind: Vec<u8>,

    /// 1 where somebody signed and all did by their address's Taproot key alone, no script told.
    #[serde(skip_serializing_if = "zeros")]
    pub taproot_key_only: Vec<u8>,

    /// The last hex digit of its ID, all in one text.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub look: String,

    /// How many people signed it.
    #[serde(skip_serializing_if = "zeros")]
    pub signers: Vec<u32>,

    /// Each who signed: 0 somebody new, who gets the next number; 1 the same as the one before, in the block before too;
    /// else their number and 2. The numbers are those from before this step.
    #[serde(skip_serializing_if = "zeros")]
    pub who: Vec<u32>,

    /// Of each somebody new, the last four hex digits of what their key's own address carries: its hash, or the key itself
    /// in a Taproot one. Of the first who signs for a script's address (`3…` or a long `bc1q…`), those of that address's
    /// hash instead. All in one text.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub face: String,

    /// How old the oldest address is that they signed for at the payment they stand at: 0 in no block yet, then 1 for the
    /// last 6 blocks, 2 for 144, 3 for 4,320, 4 for 52,560, 5 for 262,800, 6 before. 4 for keys without an address. 7 if it
    /// can't be read: `coins` may be too few then.
    #[serde(skip_serializing_if = "zeros")]
    pub age: Vec<u8>,

    /// How many coins those addresses still hold once all that waits is through: 0 none, 1 up to 9, 2 up to 99, 3 more. An
    /// address counts for one person: the first who signed for it at the newest payment it pays for, if they stand there.
    #[serde(skip_serializing_if = "zeros")]
    pub coins: Vec<u8>,
}

fn zeros<T: Default + PartialEq>(column: &[T]) -> bool {
    column.iter().all(|value| *value == T::default())
}

/// A payment of a version of the queue: its number and its ID. Returned by `GET /api/mempool/queue/{version}/{payment}`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct MempoolQueuePayment {
    pub number: u32,
    pub txid: Txid,
}
