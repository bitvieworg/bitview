macro_rules! with_transaction_features {
    ($macro:ident) => {
        $macro! {
            features {
                /// Transactions that create or, outside coinbase, spend at least one P2PK output: a key of a
                /// size its first byte says, then `OP_CHECKSIG`.
                #[traversable(lead = leads::P2PK_TRANSACTIONS)]
                p2pk: has_p2pk, P2PK = 0;
                /// Transactions that create or, outside coinbase, spend at least one pay-to-public-key-hash output.
                #[traversable(lead = leads::P2PKH_TRANSACTIONS)]
                p2pkh: has_p2pkh, P2PKH = 2;
                /// Transactions that create or, outside coinbase, spend at least one output Bitcoin Core reads as
                /// bare multisig.
                #[traversable(lead = leads::P2MS_TRANSACTIONS)]
                p2ms: has_p2ms, P2MS = 1;
                /// Transactions that create or, outside coinbase, spend at least one pay-to-script-hash output.
                #[traversable(lead = leads::P2SH_TRANSACTIONS)]
                p2sh: has_p2sh, P2SH = 3;
                /// Transactions that create or, outside coinbase, spend at least one version-0
                /// pay-to-witness-public-key-hash output.
                #[traversable(lead = leads::P2WPKH_TRANSACTIONS)]
                p2wpkh: has_p2wpkh, P2WPKH = 4;
                /// Transactions that create or, outside coinbase, spend at least one version-0
                /// pay-to-witness-script-hash output.
                #[traversable(lead = leads::P2WSH_TRANSACTIONS)]
                p2wsh: has_p2wsh, P2WSH = 5;
                /// Transactions that create or, outside coinbase, spend at least one pay-to-Taproot output.
                #[traversable(lead = leads::P2TR_TRANSACTIONS)]
                p2tr: has_p2tr, P2TR = 6;
                /// Transactions that create or, outside coinbase, spend at least one pay-to-Anchor output matching
                /// `OP_1 PUSHBYTES_2 0x4e73`.
                #[traversable(lead = leads::P2A_TRANSACTIONS)]
                p2a: has_p2a, P2A = 7;
                /// Transactions that create or, outside coinbase, spend at least one output with an empty locking
                /// script.
                #[traversable(lead = leads::EMPTY_SCRIPT_TRANSACTIONS)]
                empty_script: has_empty_script, EMPTY = 9;
                /// Transactions that create or, outside coinbase, spend at least one output not matching another
                /// recognized locking-script type.
                #[traversable(lead = leads::UNKNOWN_SCRIPT_TRANSACTIONS)]
                unknown_script: has_unknown_script, UNKNOWN = 10;
                /// Transactions that create or, outside coinbase, spend at least one output locked by a script built
                /// to a hash-based post-quantum scheme (QSB, PQB, PQSB and the Binohash family), recognized by
                /// mempool.space's rule (mempool/mempool#7035): a bare script, made or spent, or one wrapped in P2SH,
                /// P2WSH or a Taproot leaf, seen only once a spend reveals it. A match means the script follows a
                /// scheme, not that its coins are safe.
                #[traversable(lead = leads::POST_QUANTUM_TRANSACTIONS)]
                post_quantum_script: has_post_quantum_script, POST_QUANTUM_SCRIPT = 24;
                /// Transactions that create at least one `op_return` output: `OP_RETURN` and then only
                /// pushes, Core's nulldata.
                #[traversable(lead = "Transactions with OP_RETURN outputs: data written on the chain.")]
                op_return: has_op_return, OP_RETURN = 8;
                /// Transactions that create an output shaped as a P2PK whose public key is invalid, or one
                /// shaped as a bare multisig containing an invalid or recognized burn public key.
                #[traversable(lead = leads::FAKE_PUBKEY_TRANSACTIONS)]
                fake_pubkey: has_fake_pubkey, FAKE_PUBKEY = 11;
                /// Transactions containing a consecutive run of P2WSH outputs whose 32-byte programs encode a
                /// big-endian two-byte payload length and the required zero padding in the final program. A
                /// payload that fills its programs exactly, with no padding, counts only if it takes two outputs
                /// or more, the last holding at most 10,000 sats.
                #[traversable(lead = leads::FAKE_SCRIPTHASH_TRANSACTIONS)]
                fake_scripthash: has_fake_scripthash, FAKE_SCRIPTHASH = 12;
                /// Transactions where at least one Taproot script-path input contains the Ordinals envelope prefix
                /// `OP_0 OP_IF PUSH 'ord'` in its tapscript.
                #[traversable(lead = leads::INSCRIPTION_TRANSACTIONS)]
                inscription: has_inscription, INSCRIPTION = 13;
                /// Transactions where at least one Taproot input with more than one witness element ends in an annex
                /// whose first byte is `0x50`.
                #[traversable(lead = leads::ANNEX_TRANSACTIONS)]
                annex: has_annex, ANNEX = 14;
                /// Transactions containing at least one detected ECDSA or Schnorr signature using the `SIGHASH_ALL`
                /// base type, which commits to every output. `SIGHASH_ANYONECANPAY`, tracked separately, can narrow
                /// the input commitment.
                #[traversable(lead = leads::SIGHASH_ALL_TRANSACTIONS)]
                sighash_all: has_sighash_all, SIGHASH_ALL = 15;
                /// Transactions containing at least one detected ECDSA or Schnorr signature using the `SIGHASH_NONE`
                /// base type, which commits to no transaction outputs.
                #[traversable(lead = leads::SIGHASH_NONE_TRANSACTIONS)]
                sighash_none: has_sighash_none, SIGHASH_NONE = 16;
                /// Transactions containing at least one detected ECDSA or Schnorr signature using the
                /// `SIGHASH_SINGLE` base type, which normally commits only to the output at the signing input's
                /// position. Legacy signatures without a corresponding output retain Bitcoin's historical
                /// `SIGHASH_SINGLE` bug.
                #[traversable(lead = leads::SIGHASH_SINGLE_TRANSACTIONS)]
                sighash_single: has_sighash_single, SIGHASH_SINGLE = 17;
                /// Transactions containing at least one detected Taproot `SIGHASH_DEFAULT` signature. Taproot's
                /// omitted hash-type byte has the same commitments as `SIGHASH_ALL` without `SIGHASH_ANYONECANPAY`.
                #[traversable(lead = leads::SIGHASH_DEFAULT_TRANSACTIONS)]
                sighash_default: has_sighash_default, SIGHASH_DEFAULT = 18;
                /// Transactions containing at least one detected ECDSA or Schnorr signature with the
                /// `SIGHASH_ANYONECANPAY` modifier, which commits only to the signing input rather than every input.
                /// This is independent of ALL, NONE, and SINGLE.
                #[traversable(lead = leads::SIGHASH_ANYONE_CAN_PAY_TRANSACTIONS)]
                sighash_anyone_can_pay: has_sighash_anyone_can_pay, SIGHASH_ANYONE_CAN_PAY = 19;
                /// Transactions with at least one input sequence number below `0xfffffffe`, the explicit opt-in RBF
                /// signal defined by BIP 125. This is a mechanical sequence signal: it does not prove the transaction
                /// was replaceable or replaced, does not include inherited signaling, and does not account for
                /// full-RBF policy. Coinbase transactions are evaluated by the same sequence rule.
                #[traversable(lead = leads::RBF_TRANSACTIONS)]
                rbf_signaling: is_rbf_signaling, RBF_SIGNALING = 22;
                /// Non-coinbase transactions with at least one output below the type-specific dust threshold: 672
                /// sats for P2PK65, 576 for P2PK33, 546 for P2PKH, 540 for P2SH, 294 for P2WPKH, 330 for P2WSH or
                /// P2TR, 240 for P2A, and 471 for an empty script. P2MS and unknown scripts use their computed
                /// minimal non-dust value; unspendable outputs (OP_RETURN, or a script over 10,000 bytes) are
                /// excluded, as in Core.
                #[traversable(lead = leads::DUST_TRANSACTIONS)]
                dust_output: has_dust_output, DUST_OUTPUT = 21;
                /// Version-1 transactions tagged as EPOBC colored-coin transfers or issuances: the first
                /// input's sequence number is below 4,096 (bits 12 to 31 zero) and its low six bits are
                /// 51 (transfer) or 37 (genesis), the remaining bits giving the padding, as ChromaWay's
                /// reference implementation writes them, and the first input is not a Taproot spend (no EPOBC
                /// wallet made one; small sequence numbers there carry the tag by chance). EPOBC carries no
                /// `OP_RETURN` payload.
                #[traversable(lead = leads::EPOBC_TRANSACTIONS)]
                epobc: is_epobc, EPOBC = 23;
            }
            flags {
                #[traversable(hidden)]
                is_unconditionally_nonstandard: UNCONDITIONALLY_NONSTANDARD = 20;
            }
        }
    };
}
