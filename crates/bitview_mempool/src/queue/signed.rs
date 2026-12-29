//! Who signed a payment, by one rule: a person is a key in the script, or handed in beside it, for which a signature
//! handed in verifies. The first who signs for a script's hash is told by that address ([`signers`]).
//!
//! No script is run, so a key whose signature the script drops unread is named too: it did sign. A key alone needs no
//! check, as no node passes on a payment with a failing signature. Held against running every script of a day's 1,212,561
//! inputs, the rule named somebody else for 8.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    sync::LazyLock,
};

use bitcoin::{
    Script, TapLeafHash, TxOut, Witness,
    consensus::deserialize,
    ecdsa,
    hashes::{Hash, hash160},
    secp256k1::{Message, PublicKey, Secp256k1, VerifyOnly, XOnlyPublicKey},
    sighash::{Annex, EcdsaSighashType, Prevouts, SighashCache},
    taproot::{self, LeafVersion},
};
use bitview_primitives::{AddrHash, OutputType, Transaction};

/// How often a key is tried against a signature in one payment at most, some 30 ms: past it nobody more is named. The most
/// in a day of 834,597 payments was 822.
const CHECKS: u32 = 1_500;

static SECP: LazyLock<Secp256k1<VerifyOnly>> = LazyLock::new(Secp256k1::verification_only);

/// A key as its own address carries it: the 20-byte hash behind `1…` and `bc1q…`, after zeros, or the key itself behind
/// `bc1p…`. Or a script's hash as its address carries it, `3…` or a long `bc1q…`.
pub type Person = [u8; 32];

pub type Address = (OutputType, AddrHash);

/// Somebody who signed for coins of one address.
#[derive(Clone)]
pub struct Signer {
    /// Which of the payment's people.
    pub who: u32,
    /// An input that spends from that address.
    pub input: u32,
    /// The address as the chain's index knows it; none for a script without one.
    pub address: Option<Address>,
    /// Whether they signed as the address's own Taproot key, no script told.
    pub key_only: bool,
}

/// Everybody who signed `tx`, input by input and in each script's order, and what each signed for, once for an address.
/// Nobody before all that it spends is known. The first for an address that is a script's hash is told by it: its keys are
/// in no block before it's spent from, and so it's the same person before and after, wherever it stands in a payment. A key
/// that signs for several such addresses is several people: 1 in 4,300 over 72 blocks, one of them 700 in one payment. Not
/// in Taproot, where that is common, as who mints tokens signs with one key for hundreds of addresses, each used once.
pub fn signers(tx: &Transaction) -> (Vec<Person>, Vec<Signer>) {
    let (mut people, mut all) = Default::default();
    if !tx.is_resolved() {
        return (people, all);
    }
    let mut signing = None;
    let mut told = HashSet::new();
    let mut known = HashMap::new();
    for (input, txin) in tx.input.iter().enumerate() {
        let prevout = txin.prevout.as_ref().expect("resolved");
        let script = &prevout.script_pubkey;
        let (persons, key_only) = of_input(tx, input, script, &mut signing);
        for key in persons {
            if told.insert((key, script)) {
                let person = script_hash(script).filter(|hash| !known.contains_key(hash)).unwrap_or(key);
                let who = *known.entry(person).or_insert_with(|| {
                    people.push(person);
                    people.len() as u32 - 1
                });
                let address = prevout.addr_bytes().map(|bytes| ((&bytes).into(), (&bytes).into()));
                all.push(Signer { who, input: input as u32, address, key_only });
            }
        }
    }
    (people, all)
}

/// What the signatures of one kind of script sign.
enum Rules<'a> {
    Legacy,
    Witness,
    Taproot(TapLeafHash, Option<Annex<'a>>),
}

/// Who signed an input that spends from `own`, and whether as its Taproot key.
fn of_input(tx: &Transaction, input: usize, own: &Script, signing: &mut Option<Signing>) -> (Vec<Person>, bool) {
    let txin = &tx.input[input];
    let mut given = pushes(&txin.script_sig);
    let mut lock = own;
    if own.is_p2sh() {
        let Some(script) = given.pop() else { return Default::default() };
        lock = Script::from_bytes(script);
    }
    // One key alone: its hash is the lock's.
    if lock.is_p2wpkh() {
        return (vec![padded(&lock.as_bytes()[2..])], false);
    }
    if lock.is_p2pkh() {
        let stands = given.first().is_some_and(|signature| !signs_nothing(tx, input, signature));
        return (stands.then(|| padded(&lock.as_bytes()[3..23])).into_iter().collect(), false);
    }
    let mut rules = Rules::Legacy;
    let mut script = lock;
    if lock.is_p2wsh() {
        given = txin.witness.iter().collect();
        let Some(told) = given.pop() else { return Default::default() };
        (script, rules) = (Script::from_bytes(told), Rules::Witness);
    } else if own.is_p2tr() {
        given = txin.witness.iter().collect();
        let annex = annex(&txin.witness);
        given.truncate(given.len() - usize::from(annex.is_some()));
        if given.len() == 1 {
            return (vec![padded(&own.as_bytes()[2..])], true);
        }
        let (Some(control), Some(told)) = (given.pop(), given.pop()) else { return Default::default() };
        script = Script::from_bytes(told);
        let Some(version) = control.first().and_then(|first| LeafVersion::from_consensus(first & 0xfe).ok()) else {
            return Default::default();
        };
        rules = Rules::Taproot(TapLeafHash::from_script(script, version), annex);
    }
    let taproot = matches!(rules, Rules::Taproot(..));

    let keys: Vec<&[u8]> = pushes(script)
        .into_iter()
        .chain(given.iter().copied())
        .filter(|key| match key.len() {
            32 => taproot,
            33 => !taproot && matches!(key[0], 2 | 3),
            65 => !taproot && key[0] == 4,
            _ => false,
        })
        .collect();
    let mut left: Vec<&[u8]> = given
        .into_iter()
        .filter(|signature| match signature.len() {
            64 | 65 if taproot => true,
            9..=73 if !taproot => signature[0] == 0x30 && !signs_nothing(tx, input, signature),
            _ => false,
        })
        .collect();
    if keys.is_empty() || left.is_empty() {
        return Default::default();
    }
    let signing = signing.get_or_insert_with(|| Signing::of(tx));
    let mut found = vec![false; keys.len()];
    // Both lists in order, as the network walks them, then what is left from the other end, as scripts that check one
    // key after another have it. So a key costs two checks at most.
    for _ in 0..2 {
        left.reverse();
        let mut next = left.pop().map(|signature| (signature, signing.read(input, script, &rules, signature)));
        for (key, found) in keys.iter().zip(&mut found) {
            let Some((_, signature)) = &next else { break };
            if !*found && signature.as_ref().is_some_and(|signature| signing.checks.next().is_some() && signature.is_by(key)) {
                *found = true;
                next = left.pop().map(|signature| (signature, signing.read(input, script, &rules, signature)));
            }
        }
        left.extend(next.map(|(signature, _)| signature));
    }
    let person = |key: &[u8]| if taproot { padded(key) } else { padded(hash160::Hash::hash(key).as_byte_array()) };
    (keys.into_iter().zip(found).filter(|(_, found)| *found).map(|(key, _)| person(key)).collect(), false)
}

/// A `SINGLE` signature from before SegWit without an output of its input's number signs the number 1, whatever the
/// payment: anybody's old one fits, so it says nothing.
fn signs_nothing(tx: &Transaction, input: usize, signature: &[u8]) -> bool {
    input >= tx.output.len() && signature.last().is_some_and(|last| last & 0x1f == 3)
}

fn annex(witness: &Witness) -> Option<Annex<'_>> {
    (witness.len() > 1).then(|| witness.last()).flatten().and_then(|last| Annex::new(last).ok())
}

/// What a script pushes, in order.
fn pushes(script: &Script) -> Vec<&[u8]> {
    script.instructions().map_while(Result::ok).filter_map(|part| part.push_bytes().map(|bytes| bytes.as_bytes())).collect()
}

fn script_hash(script: &Script) -> Option<Person> {
    let hash = if script.is_p2sh() { 2..22 } else if script.is_p2wsh() { 2..34 } else { return None };
    Some(padded(&script.as_bytes()[hash]))
}

fn padded(bytes: &[u8]) -> Person {
    let mut person = [0; 32];
    person[32 - bytes.len()..].copy_from_slice(bytes);
    person
}

/// A signature with what it signs.
enum Signature {
    Ecdsa(Message, ecdsa::Signature),
    Schnorr(Message, taproot::Signature),
}

impl Signature {
    fn is_by(&self, key: &[u8]) -> bool {
        match self {
            Self::Ecdsa(message, signature) => PublicKey::from_slice(key)
                .is_ok_and(|key| SECP.verify_ecdsa(message, &signature.signature, &key).is_ok()),
            Self::Schnorr(message, signature) => XOnlyPublicKey::from_slice(key)
                .is_ok_and(|key| SECP.verify_schnorr(&signature.signature, message, &key).is_ok()),
        }
    }
}

/// A payment in the form its signatures sign, made for the first that needs a check.
struct Signing {
    cache: SighashCache<bitcoin::Transaction>,
    spent: Vec<TxOut>,
    checks: Range<u32>,
}

impl Signing {
    fn of(tx: &Transaction) -> Self {
        let spent = tx.input.iter().map(|txin| txin.prevout.as_ref().expect("resolved"));
        Self {
            cache: SighashCache::new(deserialize(&tx.encode_bytes()).expect("a payment encodes as it is read")),
            spent: spent
                .map(|out| TxOut { value: out.value.into(), script_pubkey: out.script_pubkey.clone() })
                .collect(),
            checks: 0..CHECKS,
        }
    }

    fn read(&mut self, input: usize, script: &Script, rules: &Rules<'_>, bytes: &[u8]) -> Option<Signature> {
        let cache = &mut self.cache;
        if let Rules::Taproot(leaf, annex) = rules {
            let signature = taproot::Signature::from_slice(bytes).ok()?;
            let (spent, leaf) = (Prevouts::All(&self.spent), Some((*leaf, u32::MAX)));
            let hash = cache.taproot_signature_hash(input, &spent, annex.clone(), leaf, signature.sighash_type).ok()?;
            return Some(Signature::Schnorr(Message::from_digest(hash.to_byte_array()), signature));
        }
        let mut signature = ecdsa::Signature::from_slice(bytes).ok()?;
        signature.signature.normalize_s();
        let kind: EcdsaSighashType = signature.sighash_type;
        let digest = if matches!(rules, Rules::Witness) {
            cache.p2wsh_signature_hash(input, script, self.spent[input].value, kind).ok()?.to_byte_array()
        } else {
            cache.legacy_signature_hash(input, script, kind.to_u32()).ok()?.to_byte_array()
        };
        Some(Signature::Ecdsa(Message::from_digest(digest), signature))
    }
}
