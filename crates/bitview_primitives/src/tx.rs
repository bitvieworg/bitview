use bitcoin::{
    Script, Transaction as BitcoinTransaction, TxIn as BitcoinTxIn, TxOut as BitcoinTxOut, Witness,
    OutPoint, absolute::LockTime, consensus::{Encodable, encode::VarInt}, constants::WITNESS_SCALE_FACTOR,
    transaction::Version,
};
#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    RawLockTime, Sats, SigOpCount, SigOps, TxIn, TxIndex, TxOut, TxStatus, TxVersionRaw, Txid,
    VSize, Weight,
};

/// Transaction information compatible with mempool.space API format
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(
    feature = "schemars",
    derive(JsonSchema),
    schemars(transform = crate::every_key_required)
)]
pub struct Transaction {
    /// Internal transaction index (Bitview's own, not in mempool.space)
    #[cfg_attr(feature = "schemars", schemars(example = TxIndex::new(0)))]
    pub index: Option<TxIndex>,

    #[cfg_attr(
        feature = "schemars",
        schemars(example = "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b")
    )]
    pub txid: Txid,

    /// Transaction version (the protocol's 32 bits read unsigned, as Esplora reports them; may contain non-standard values in coinbase txs)
    #[cfg_attr(feature = "schemars", schemars(example = 2))]
    pub version: TxVersionRaw,

    #[cfg_attr(feature = "schemars", schemars(example = 0))]
    #[serde(rename = "locktime")]
    pub lock_time: RawLockTime,

    /// Transaction inputs
    #[serde(rename = "vin")]
    pub input: Vec<TxIn>,

    /// Transaction outputs
    #[serde(rename = "vout")]
    pub output: Vec<TxOut>,

    /// Transaction size in bytes
    #[cfg_attr(feature = "schemars", schemars(example = 222))]
    #[serde(rename = "size")]
    pub total_size: usize,

    #[cfg_attr(feature = "schemars", schemars(example = 558))]
    pub weight: Weight,

    /// BIP-141 signature-operation cost
    #[cfg_attr(feature = "schemars", schemars(example = SigOps::new(1)))]
    #[serde(rename = "sigops")]
    pub total_sigop_cost: SigOps,

    /// Transaction fee in satoshis
    #[cfg_attr(feature = "schemars", schemars(example = Sats::new(31)))]
    pub fee: Sats,

    pub status: TxStatus,
}

impl Transaction {
    /// Whether every input's prevout is known (what its fee, sigops and spent addresses need).
    #[inline]
    pub fn is_resolved(&self) -> bool {
        self.input.iter().all(|txin| txin.prevout.is_some())
    }

    /// Canonical Bitcoin protocol bytes.
    pub fn encode_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.total_size);
        self.encode_into(&mut buf);
        buf
    }

    /// Appends the canonical Bitcoin protocol bytes, each field by `bitcoin`'s own encoder: a
    /// `bitcoin::Transaction` made for it would copy every script and witness first.
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        fn put(field: &impl Encodable, out: &mut Vec<u8>) {
            field.consensus_encode(out).expect("in-memory consensus_encode is infallible");
        }
        let segwit = self.input.iter().any(|input| !input.witness.is_empty());
        put(&Version::from(self.version), out);
        if segwit {
            out.extend([0, 1]);
        }
        put(&VarInt::from(self.input.len()), out);
        for input in &self.input {
            put(&OutPoint::new((&input.txid).into(), u32::from(input.vout)), out);
            put(&input.script_sig, out);
            put(&input.sequence, out);
        }
        put(&VarInt::from(self.output.len()), out);
        for output in &self.output {
            put(&u64::from(output.value), out);
            put(&output.script_pubkey, out);
        }
        if segwit {
            for input in &self.input {
                put(&input.witness, out);
            }
        }
        put(&LockTime::from(self.lock_time), out);
    }

    /// Virtual size in vbytes (weight / 4, rounded up)
    #[inline]
    pub fn vsize(&self) -> VSize {
        VSize::from(self.weight)
    }

    /// Recompute `total_sigop_cost` once prevouts are filled in, without rebuilding the
    /// transaction.
    pub fn refresh_sigops(&mut self) {
        self.total_sigop_cost = self.total_sigop_cost();
    }

    /// Total sigop cost (BIP-141 weight units), counted as Core's `GetTransactionSigOpCost`,
    /// reading prevouts from `TxIn.prevout`. Inputs whose `prevout` is `None` skip the P2SH and
    /// witness components - legacy script-sig sigops are still counted.
    fn total_sigop_cost(&self) -> SigOps {
        let mut legacy: usize = 0;
        let mut redeem: usize = 0;
        let mut witness: usize = 0;

        for input in &self.input {
            legacy += SigOpCount::of(&input.script_sig).legacy;

            let Some(prevout) = input.prevout.as_ref() else {
                continue;
            };
            let spk: &Script = &prevout.script_pubkey;

            let redeem_script = spk
                .is_p2sh()
                .then(|| input.script_sig.redeem_script())
                .flatten();

            if let Some(rs) = redeem_script {
                redeem += SigOpCount::of(rs).accurate;
            }

            let witness_program: Option<&Script> = if spk.is_witness_program() {
                Some(spk)
            } else {
                redeem_script
            };

            if let Some(wp) = witness_program {
                witness += count_sigops_with_witness_program(&input.witness, wp);
            }
        }

        for output in &self.output {
            legacy += SigOpCount::of(&output.script_pubkey).legacy;
        }

        SigOps::from((legacy + redeem) * WITNESS_SCALE_FACTOR + witness)
    }
}

fn count_sigops_with_witness_program(witness: &Witness, witness_program: &Script) -> usize {
    if witness_program.is_p2wpkh() {
        1
    } else if witness_program.is_p2wsh() {
        witness
            .witness_script()
            .map_or(0, |script| SigOpCount::of(script).accurate)
    } else {
        0
    }
}

/// Lossless: the canonical `bitcoin::Transaction`.
impl From<&Transaction> for BitcoinTransaction {
    #[inline]
    fn from(tx: &Transaction) -> Self {
        Self {
            version: tx.version.into(),
            lock_time: tx.lock_time.into(),
            input: tx.input.iter().map(BitcoinTxIn::from).collect(),
            output: tx.output.iter().map(BitcoinTxOut::from).collect(),
        }
    }
}
