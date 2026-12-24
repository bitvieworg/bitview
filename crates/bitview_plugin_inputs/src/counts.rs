use bitview_primitives::choices;
use std::ops::Range;

use bitview_compute::write_locked;
use bitview_plugin_indexer::{BlockCounterVecs, Indexer};
use bitview_plugin_mappings::{HeightOfVec, Vecs as MappingsVecs};
use bitview_primitives::{Bytes32, Count, TxOutIndex};
use bitview_traversable::{Compact, Traversable};
use bitview_vecs::{
    CumulativeRolling, LazyWindowStartVec, PerBlockCumulativeRolling, counter_group,
    shapes::Windows,
};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Height, Version, Weight32};
use vecdb::{
    AnyVec, Database, ImportableVec, PcoVec, ReadableVec, Rw, StorageMode, UnaryTransform, VecIndex, WritableVec,
};

/// What inputs reveal when they spend: signatures, keys, scripts, how old the coins are.
#[derive(Traversable)]
pub(crate) struct Counts<M: StorageMode = Rw> {
    #[traversable(flatten)]
    revealed: Revealed<M>,
    #[traversable(flatten)]
    pub(crate) ages: SpendAges<M>,
    /// Coinbase transactions with a witness.
    #[traversable(lead = "Coinbase witnesses: blocks whose first transaction, the one paying the miner, carries witness data.")]
    coinbase_witness: CumulativeRolling<Count, M>,
}

/// The non-critical-path counters of [`Counts`], computed after spend ages finish.
pub(crate) struct CountsTail<'a> {
    revealed: &'a mut Revealed,
    coinbase_witness: &'a mut CumulativeRolling<Count>,
}

impl CountsTail<'_> {
    pub(crate) fn compute(self, indexer: &Indexer, start: Height, exit: &Exit) -> Result<()> {
        self.revealed
            .compute(start, &indexer.vecs().transactions.counters, exit)?;
        compute_coinbase_witness(self.coinbase_witness, indexer, start, exit)
    }
}

impl Counts {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        Ok(Self {
            revealed: Revealed::import(db, version, mappings, window_starts)?,
            ages: SpendAges::import(db, version, mappings, window_starts)?,
            coinbase_witness: CumulativeRolling::import(
                db,
                "coinbase_witness_block_count",
                version,
                mappings,
                window_starts,
            )?,
        })
    }

    pub(crate) fn split(&mut self) -> (&mut SpendAges, CountsTail<'_>) {
        (
            &mut self.ages,
            CountsTail {
                revealed: &mut self.revealed,
                coinbase_witness: &mut self.coinbase_witness,
            },
        )
    }
}

counter_group! {
    BlockCounterVecs;

    struct Revealed {
        signatures: InputSignatures,
        #[traversable(lead = "Public keys in inputs: the keys shown when coins are spent, written short or in full.")]
        pubkeys: Pubkeys,
        #[traversable(lead = "SegWit inside P2SH: SegWit coins at the older kind of address, starting with 3, which wallets without SegWit can pay.")]
        nested_segwit: NestedSegwit,
        #[traversable(lead = "Inputs by several keys: coins locked so that a set number of keys must sign.")]
        multisig: Multisig,
        #[traversable(lead = "Script commands: how often each one stands in the scripts that spending coins shows.")]
        opcodes: Opcodes,
        #[traversable(flatten)]
        inputs: Inputs,
    }

    struct InputSignatures {
        #[traversable(lead = "Schnorr signatures: the kind Taproot brought, shorter than the ones before.")]
        schnorr: SchnorrSignatures,
        ecdsa: EcdsaSignatures,
    }

    struct EcdsaSignatures {
        #[traversable(flatten)]
        #[traversable(lead = "ECDSA signatures: Bitcoin's first kind, used by every coin that isn't at a Taproot address.")]
        totals: EcdsaTotals,
        /// By the signature's length in bytes, sighash byte included.
        #[traversable(lead = "ECDSA signatures by length: how many bytes each one takes.")]
        length: EcdsaLengths,
        /// By the sighash byte.
        #[traversable(lead = "ECDSA signatures by what they cover: which parts of the transaction no one can change after the signing.")]
        sighash: EcdsaSighashes,
    }
}

counter_group! {
    BlockCounterVecs;

    #[traversable(choice = choices::SHOWN)]
    struct SchnorrSignatures {
        /// Taproot signatures: 64 bytes, or 65 whose last byte names a sighash type other than
        /// the default, in a key-path spend's witness or a tapscript spend's arguments.
        #[traversable(lead = "Schnorr signatures in inputs.")]
        #[traversable(choice = "how many")]
        count: Count => schnorr_signature_count,
        /// The bytes of those signatures, sighash bytes included.
        #[traversable(lead = "Bytes of Schnorr signatures in inputs.")]
        #[traversable(choice = "their size")]
        bytes: Bytes => schnorr_signature_bytes,
    }

    #[traversable(choice = choices::SHOWN)]
    struct EcdsaTotals {
        /// ECDSA signatures in inputs: strict DER, or a lax encoding secp256k1 parses, in the
        /// places each spent type carries them.
        #[traversable(lead = "ECDSA signatures in inputs.")]
        #[traversable(choice = "how many")]
        count: Count => ecdsa_signature_count,
        /// The bytes of those signatures, sighash bytes included.
        #[traversable(lead = "Bytes of ECDSA signatures in inputs.")]
        #[traversable(choice = "their size")]
        bytes: Bytes => ecdsa_signature_bytes,
        /// ECDSA signatures in strict DER, the encoding BIP-66 requires.
        #[traversable(lead = "ECDSA signatures in strict DER.")]
        #[traversable(choice = "strictly written")]
        strict_der: Count => strict_der_ecdsa_signature_count,
        /// ECDSA signatures whose r is below 2^255.
        #[traversable(lead = "ECDSA signatures with a low r.")]
        #[traversable(choice = "with a low R")]
        low_r: Count => low_r_ecdsa_signature_count,
        /// ECDSA signatures whose s is at most half the curve order.
        #[traversable(lead = "ECDSA signatures with a low s.")]
        #[traversable(choice = "with a low S")]
        low_s: Count => low_s_ecdsa_signature_count,
        /// ECDSA signatures with both a low r and a low s.
        #[traversable(lead = "ECDSA signatures with both r and s low.")]
        #[traversable(choice = "with both low")]
        low_r_low_s: Count => low_r_low_s_ecdsa_signature_count,
    }

    #[traversable(choice = "How long", opens = _71_bytes)]
    struct EcdsaLengths {
        #[traversable(lead = "ECDSA signatures of 70 bytes.")]
        #[traversable(choice = "70 bytes")]
        _70_bytes: Count => ecdsa_70_bytes_signature_count,
        #[traversable(lead = "ECDSA signatures of 71 bytes.")]
        #[traversable(choice = "71 bytes")]
        _71_bytes: Count => ecdsa_71_bytes_signature_count,
        #[traversable(lead = "ECDSA signatures of 72 bytes.")]
        #[traversable(choice = "72 bytes")]
        _72_bytes: Count => ecdsa_72_bytes_signature_count,
        #[traversable(lead = "ECDSA signatures of 73 bytes.")]
        #[traversable(choice = "73 bytes")]
        _73_bytes: Count => ecdsa_73_bytes_signature_count,
        #[traversable(lead = "ECDSA signatures of 74 bytes.")]
        #[traversable(choice = "74 bytes")]
        _74_bytes: Count => ecdsa_74_bytes_signature_count,
        #[traversable(lead = "ECDSA signatures of 75 bytes or more.")]
        #[traversable(choice = "over 74 bytes")]
        over_74_bytes: Count => ecdsa_over_74_bytes_signature_count,
    }

    #[traversable(choice = "What they cover", opens = all)]
    struct EcdsaSighashes {
        #[traversable(lead = "ECDSA signatures with SIGHASH_ALL.")]
        #[traversable(choice = "ALL")]
        all: Count => sighash_all_ecdsa_signature_count,
        #[traversable(lead = "ECDSA signatures with SIGHASH_NONE.")]
        #[traversable(choice = "NONE")]
        none: Count => sighash_none_ecdsa_signature_count,
        #[traversable(lead = "ECDSA signatures with SIGHASH_SINGLE.")]
        #[traversable(choice = "SINGLE")]
        single: Count => sighash_single_ecdsa_signature_count,
        #[traversable(lead = "ECDSA signatures with SIGHASH_ALL and ANYONECANPAY.")]
        #[traversable(choice = "ALL, one input")]
        all_anyone_can_pay: Count => sighash_all_anyone_can_pay_ecdsa_signature_count,
        #[traversable(lead = "ECDSA signatures with SIGHASH_NONE and ANYONECANPAY.")]
        #[traversable(choice = "NONE, one input")]
        none_anyone_can_pay: Count => sighash_none_anyone_can_pay_ecdsa_signature_count,
        #[traversable(lead = "ECDSA signatures with SIGHASH_SINGLE and ANYONECANPAY.")]
        #[traversable(choice = "SINGLE, one input")]
        single_anyone_can_pay: Count => sighash_single_anyone_can_pay_ecdsa_signature_count,
    }

    #[traversable(choice = "How they are written", opens = compressed)]
    struct Pubkeys {
        /// 33-byte public keys that inputs reveal: a spend's own key, or the keys in a redeem or
        /// witness script. By shape: a key in a script isn't checked to be on the curve.
        #[traversable(lead = "Compressed public keys in inputs.")]
        #[traversable(choice = "short")]
        compressed: Count => compressed_pubkey_in_input_count,
        /// 65-byte public keys that inputs reveal, by the same rule.
        #[traversable(lead = "Uncompressed public keys in inputs.")]
        #[traversable(choice = "in full")]
        uncompressed: Count => uncompressed_pubkey_in_input_count,
    }

    #[traversable(choice = "Kind of output", opens = p2wpkh)]
    struct NestedSegwit {
        /// P2SH inputs carrying a version-0 P2WPKH program.
        #[traversable(lead = "P2SH-wrapped P2WPKH inputs.")]
        #[traversable(choice = "P2WPKH")]
        p2wpkh: Count => p2sh_p2wpkh_input_count,
        /// P2SH inputs carrying a version-0 P2WSH program.
        #[traversable(lead = "P2SH-wrapped P2WSH inputs.")]
        #[traversable(choice = "P2WSH")]
        p2wsh: Count => p2sh_p2wsh_input_count,
    }

    #[traversable(choice = "Kind of output", opens = p2sh)]
    struct Multisig {
        /// P2SH inputs whose redeem script is a multisig as Bitcoin Core reads one: `m`, then `n`
        /// keys, then `n` and `OP_CHECKMULTISIG`, with 1 <= `m` <= `n` <= 20 and every key of a
        /// size its first byte says.
        #[traversable(lead = "Multisig P2SH inputs.")]
        #[traversable(choice = "P2SH")]
        p2sh: Count => p2sh_multisig_input_count,
        /// Nested P2WSH inputs whose witness script has that form.
        #[traversable(lead = "Multisig nested P2WSH inputs.")]
        #[traversable(choice = "P2WSH inside P2SH")]
        p2sh_p2wsh: Count => p2sh_p2wsh_multisig_input_count,
        /// P2WSH inputs whose witness script has that form.
        #[traversable(lead = "Multisig P2WSH inputs.")]
        #[traversable(choice = "P2WSH")]
        p2wsh: Count => p2wsh_multisig_input_count,
    }

    /// Occurrences of each opcode in the scripts inputs reveal: tapscripts, witness scripts and
    /// redeem scripts. The fixed templates of P2PKH and P2WPKH spends aren't counted.
    #[traversable(choice = "Command", opens = checksig)]
    struct Opcodes {
        #[traversable(lead = "OP_CHECKSIG in revealed scripts.")]
        #[traversable(choice = "CHECKSIG")]
        checksig: Count => op_checksig_in_input_count,
        #[traversable(lead = "OP_CHECKSIGVERIFY in revealed scripts.")]
        #[traversable(choice = "CHECKSIGVERIFY")]
        checksigverify: Count => op_checksigverify_in_input_count,
        #[traversable(lead = "OP_CHECKMULTISIG in revealed scripts.")]
        #[traversable(choice = "CHECKMULTISIG")]
        checkmultisig: Count => op_checkmultisig_in_input_count,
        #[traversable(lead = "OP_CHECKSIGADD in revealed scripts.")]
        #[traversable(choice = "CHECKSIGADD")]
        checksigadd: Count => op_checksigadd_in_input_count,
        #[traversable(lead = "OP_CHECKLOCKTIMEVERIFY in revealed scripts.")]
        #[traversable(choice = "CHECKLOCKTIMEVERIFY")]
        checklocktimeverify: Count => op_checklocktimeverify_in_input_count,
        #[traversable(lead = "OP_CHECKSEQUENCEVERIFY in revealed scripts.")]
        #[traversable(choice = "CHECKSEQUENCEVERIFY")]
        checksequenceverify: Count => op_checksequenceverify_in_input_count,
        #[traversable(lead = "OP_HASH160 in revealed scripts.")]
        #[traversable(choice = "HASH160")]
        hash160: Count => op_hash160_in_input_count,
        #[traversable(lead = "OP_SHA256 in revealed scripts.")]
        #[traversable(choice = "SHA256")]
        sha256: Count => op_sha256_in_input_count,
        #[traversable(lead = "OP_IF in revealed scripts.")]
        #[traversable(choice = "IF")]
        r#if: Count => op_if_in_input_count,
        #[traversable(lead = "OP_NOTIF in revealed scripts.")]
        #[traversable(choice = "NOTIF")]
        notif: Count => op_notif_in_input_count,
    }

    struct Inputs {
        /// P2TR inputs spent by a script path: key-path inputs are all P2TR inputs less these.
        #[traversable(lead = "Taproot by script: Taproot coins spent by showing one of their scripts, not by a signature for the key alone.")]
        p2tr_script_path: Count => p2tr_script_path_input_count,
        /// Inputs revealing an inscription envelope in their tapscript.
        #[traversable(lead = "Inputs with an inscription: ones that put a picture, a text or another file on the chain.")]
        inscriptions: Count => inscription_input_count,
    }
}

/// A coinbase transaction has a witness when its block's witness discount (four times the size
/// less the weight) isn't all its other SegWit transactions': the header, the transaction count
/// and every transaction without a witness weigh four times their size.
fn compute_coinbase_witness(
    total: &mut CumulativeRolling<Count>,
    indexer: &Indexer,
    from: Height,
    exit: &Exit,
) -> Result<()> {
    let blocks = &indexer.vecs().blocks;
    let (size, weight) = (&*blocks.size, &*blocks.weight);
    let (segwit_size, segwit_weight) = (&*blocks.segwit_tx_size, &*blocks.segwit_tx_weight);
    let Range { start, end } = bitview_compute::Inputs::new(
        Version::ZERO,
        [size as &dyn AnyVec, weight, segwit_size, segwit_weight],
    )
    .prepare([total.stored_mut()], from.to_usize(), exit)?;
    if start < end {
        let discount = |size: Bytes32, weight: Weight32| {
            4 * u64::from(u32::from(size)) - u64::from(u32::from(weight))
        };
        let blocks = size
            .collect_range_at(start, end)
            .into_iter()
            .zip(weight.collect_range_at(start, end))
            .zip(segwit_size.collect_range_at(start, end))
            .zip(segwit_weight.collect_range_at(start, end));
        for (((size, weight), segwit_size), segwit_weight) in blocks {
            let has_witness = discount(size, weight) != discount(segwit_size, segwit_weight);
            total.push_block(Count::from(has_witness));
        }
    }
    write_locked([total.stored_mut()], exit)
}

/// How old the coins spent were, which the spends walk fills a block at a time.
#[derive(Traversable)]
pub(crate) struct SpendAges<M: StorageMode = Rw> {
    /// Inputs by how many blocks before them the output they spend was created.
    #[traversable(lead = "Spent soon after: inputs spending a coin made only a few blocks before.")]
    spent_within: SpentWithin<M>,
    #[traversable(lead = "Spent in its own block: coins made and spent within one block.")]
    same_block: PerBlockCumulativeRolling<Count, M>,
    /// The oldest output each block spends, the first created of them; null for a block that
    /// spends nothing.
    // Stored as `u64::MAX` for a block that spends nothing.
    #[traversable(lead = "Oldest spent output: the first created of those each block spends.")]
    pub(crate) oldest_output: Compact<PcoVec<Height, TxOutIndex>, Option<TxOutIndex>, M>,
    /// Height of the block that created the oldest output each block spends: when its oldest
    /// coin last moved, or was mined. Null for a block that spends nothing.
    #[traversable(lead = "Oldest spent output height: the block in which the oldest coin each block spends last moved.")]
    oldest_output_height: HeightOfVec<Height, TxOutIndex>,
}

/// Reads the marker of a block that spends nothing as none.
struct NoneAtCoinbase;

impl UnaryTransform<TxOutIndex, Option<TxOutIndex>> for NoneAtCoinbase {
    #[inline]
    fn apply(output: TxOutIndex) -> Option<TxOutIndex> {
        (output != TxOutIndex::COINBASE).then_some(output)
    }
}

#[derive(Traversable)]
#[traversable(choice = "How soon", opens = _1_block)]
struct SpentWithin<M: StorageMode = Rw> {
    #[traversable(lead = "Inputs spending an output at most 1 block old.")]
    #[traversable(choice = "1 block")]
    _1_block: PerBlockCumulativeRolling<Count, M>,
    #[traversable(lead = "Inputs spending an output at most 6 blocks old.")]
    #[traversable(choice = "6 blocks")]
    _6_blocks: PerBlockCumulativeRolling<Count, M>,
    #[traversable(lead = "Inputs spending an output at most 144 blocks old.")]
    #[traversable(choice = "144 blocks, a day")]
    _144_blocks: PerBlockCumulativeRolling<Count, M>,
    #[traversable(lead = "Inputs spending an output at most 2,016 blocks old.")]
    #[traversable(choice = "2,016 blocks, two weeks")]
    _2016_blocks: PerBlockCumulativeRolling<Count, M>,
}

impl SpendAges {
    /// The ages `spent_within` counts up to, in blocks.
    pub(crate) const AGES: [u32; 4] = [1, 6, 144, 2016];

    fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let count = |name: &str| {
            PerBlockCumulativeRolling::import(db, name, version, mappings, window_starts)
        };
        let within = |blocks: u32| {
            let unit = if blocks == 1 { "block" } else { "blocks" };
            count(&format!("within_{blocks}_{unit}_spent_utxo_count"))
        };
        let oldest_output = Compact::named_with::<NoneAtCoinbase>(
            PcoVec::import(db, "oldest_spent_txout_index", version)?,
            "oldest_spent_txout_index",
        );
        let oldest_output_height =
            HeightOfVec::new("oldest_spent_txout_height", oldest_output.view(), &mappings.output_heights);
        let [_1_block, _6_blocks, _144_blocks, _2016_blocks] = Self::AGES.map(within);
        Ok(Self {
            spent_within: SpentWithin {
                _1_block: _1_block?,
                _6_blocks: _6_blocks?,
                _144_blocks: _144_blocks?,
                _2016_blocks: _2016_blocks?,
            },
            same_block: count("same_block_spent_utxo_count")?,
            oldest_output,
            oldest_output_height,
        })
    }

    /// Appends one block's pre-aggregated counts, those at most each of [`Self::AGES`] old and those
    /// spending an output of the block itself, and the oldest output it spends.
    pub(crate) fn push_block(
        &mut self,
        within: [u64; Self::AGES.len()],
        same_block: u64,
        oldest: TxOutIndex,
    ) {
        self.oldest_output.push(oldest);
        let w = &mut self.spent_within;
        for (total, count) in [
            &mut w._1_block,
            &mut w._6_blocks,
            &mut w._144_blocks,
            &mut w._2016_blocks,
        ]
        .into_iter()
        .chain([&mut self.same_block])
        .zip(within.into_iter().chain([same_block]))
        {
            total.push_block(Count::from(count));
        }
    }
}
