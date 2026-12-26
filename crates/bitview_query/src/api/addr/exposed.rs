use std::{iter, result::Result as StdResult, sync::Arc};

use bitcoin::{
    ScriptBuf, ScriptHash,
    hashes::{Hash, hash160, ripemd160},
    secp256k1,
};
use bitview_primitives::{AddrHash, Lengths};
use bitview_api::{AddressExposed, ExposedBy};
use bitview_primitives::{Address, AddressBytes, BlockHash, Height, OutputType, P2PKHBytes};
use vecdb::{ReadMode, ReadableVec};

use bitview_plugin_indexer::SafeLengths;

use super::parse_addr;
use crate::{Error, Query, Result};

impl Query {
    /// Whether the address's public key is on the chain or in the mempool, and the first reason:
    /// its type, a confirmed spend, a pending spend, then the same key under another address.
    pub fn addr_exposed(&self, addr: Address) -> Result<AddressExposed> {
        let bytes = parse_addr(&addr)?;
        let output_type = OutputType::from(&bytes);
        if output_type.pubkey_exposed_at_funding() {
            return Ok(AddressExposed::by(ExposedBy::Type));
        }
        if !output_type.pubkey_exposed_by_spending() {
            return Ok(AddressExposed::KEYLESS);
        }
        let siblings = siblings_of(&bytes)?;

        // The mempool first, then the address state with the pin: as `Query::addr` reads them.
        let mempool = self.mempool();
        let state = self
            .plugins()
            .addresses
            .read_state(ReadMode::Blocking)
            .ok_or_else(|| Error::updating())?;
        let pin = self.pin_safe_lengths()?;
        if state.written() != Some(pin.lengths().height) {
            return Err(Error::updating());
        }
        let spent = |bytes: &AddressBytes| -> Result<bool> {
            let Some((output_type, index)) = self.find_addr_bytes(bytes, &pin, ReadMode::Blocking)? else {
                return Ok(false);
            };
            Ok(state.addr_data(output_type, index, ReadMode::Blocking)?.0.is_pubkey_exposed(output_type))
        };
        if spent(&bytes)? {
            return Ok(AddressExposed::by(ExposedBy::Spent));
        }
        let sibling_spent = any(&siblings, spent)?;
        drop(state);

        let (pending, sibling_pending) = self.with_pending(mempool.as_deref(), &pin, |mempool, view| {
            let spends = |bytes: &AddressBytes| -> bitview_error::Result<bool> {
                Ok(mempool.addr_stats(bytes, view)?.spent_txo_count > 0)
            };
            Ok((spends(&bytes)?, any(&siblings, spends)?))
        })?;
        if pending {
            return Ok(AddressExposed::by(ExposedBy::Pending));
        }
        if sibling_spent || sibling_pending {
            return Ok(AddressExposed::by(ExposedBy::Sibling));
        }
        // The pay-to-key set holds each key's `p2pkh` form: the address itself or a sibling.
        let p2pkh = iter::once(&bytes)
            .chain(&siblings)
            .find(|address| matches!(address, AddressBytes::P2PKH(_)));
        Ok(match p2pkh {
            Some(p2pkh) if self.p2pk_keys(&pin)?.hashes.binary_search(&*AddrHash::from(p2pkh)).is_ok() => {
                AddressExposed::by(ExposedBy::Sibling)
            }
            _ => AddressExposed::hidden(),
        })
    }
}

/// Whether `is` holds for any of `addresses`, asked in order up to the first.
fn any<E>(addresses: &[AddressBytes], is: impl Fn(&AddressBytes) -> StdResult<bool, E>) -> StdResult<bool, E> {
    for address in addresses {
        if is(address)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The other addresses that show this one's key or script when they spend, as far as its own bytes
/// give them. A key's hash gives its `p2pkh` and `p2wpkh` addresses, the `p2sh` one around the
/// second, and those of the first's script (`p2sh`, `p2wsh`, `p2wsh` inside `p2sh`). A `p2wsh`
/// program gives the script's two `p2sh` addresses. A `p2sh` address gives none: its hash can't be
/// turned back.
fn siblings_of(bytes: &AddressBytes) -> Result<Vec<AddressBytes>> {
    let scripts = match bytes {
        AddressBytes::P2PKH(_) | AddressBytes::P2WPKH(_) => {
            let hash = hash160::Hash::from_slice(bytes.as_slice()).expect("20 bytes");
            let p2pkh = ScriptBuf::new_p2pkh(&hash.into());
            let p2wpkh = ScriptBuf::new_p2wpkh(&hash.into());
            let p2wsh = p2pkh.to_p2wsh();
            vec![p2wpkh.to_p2sh(), p2pkh.to_p2sh(), p2wsh.to_p2sh(), p2wsh, p2pkh, p2wpkh]
        }
        AddressBytes::P2WSH(program) => {
            // `p2sh` hashes the script with SHA-256, as the program does, then with RIPEMD-160.
            let script = ripemd160::Hash::hash(&program[..]).to_byte_array();
            vec![
                bytes.to_script_pubkey().to_p2sh(),
                ScriptBuf::new_p2sh(&ScriptHash::from_byte_array(script)),
            ]
        }
        _ => Vec::new(),
    };
    let addresses = scripts.iter().map(AddressBytes::try_from);
    Ok(addresses.filter(|address| address.as_ref().ok() != Some(bytes)).collect::<StdResult<_, _>>()?)
}

/// The public keys the chain shows in pay-to-key outputs, as the `AddrHash` of each key's `p2pkh`
/// address, and the publication they cover.
pub(crate) struct P2pkKeys {
    /// Sorted and unique, each key in both its forms ([`key_hashes`]). A `p2pkh` or `p2wpkh`
    /// address whose `p2pkh` form has one of these hashes is of a key the chain shows.
    hashes: Arc<[u64]>,
    covered: Lengths,
    /// The last block `covered` holds, to tell a reorg from growth.
    tip: BlockHash,
}

impl P2pkKeys {
    /// Whether the chain still has this entry's last block (`hash_at` reads its blocks). Every
    /// reorg since, however deep, changes the block at `covered`'s tip.
    fn is_on_chain(&self, hash_at: impl Fn(Height) -> Option<BlockHash>) -> bool {
        self.covered
            .last_height()
            .is_none_or(|height| hash_at(height) == Some(self.tip))
    }

    /// Whether the rows `covered` counts are a prefix of the chain at `height`.
    fn is_prefix_of(&self, height: Height, hash_at: impl Fn(Height) -> Option<BlockHash>) -> bool {
        self.covered.height <= height && self.is_on_chain(hash_at)
    }

    /// Whether this entry's keys are exactly the pin's: no pay-to-key address between the two,
    /// and both on the chain `hash_at` reads, the pin the earlier or the later.
    fn is_set_of(&self, pin: &SafeLengths, hash_at: impl Fn(Height) -> Option<BlockHash>) -> bool {
        let lengths = pin.lengths();
        [OutputType::P2PK33, OutputType::P2PK65]
            .into_iter()
            .all(|output_type| self.covered.to_type_index(output_type) == lengths.to_type_index(output_type))
            && lengths
                .last_height()
                .is_none_or(|height| hash_at(height) == Some(pin.tip()))
            && self.is_on_chain(hash_at)
    }
}

impl Query {
    /// The keys of the pin's pay-to-key addresses. A new publication hashes only the addresses
    /// past the ones the last entry covered (a block adds a few, 217,587 in 17 years) and merges
    /// them in. A reorg starts over under the cache's lock; so does a pin older than the entry
    /// before the latest, outside the lock, unless that entry holds the same keys. The daemon
    /// builds the first entry as it begins to serve ([`Self::warm_p2pk_keys`]).
    fn p2pk_keys(&self, pin: &SafeLengths) -> Result<Arc<P2pkKeys>> {
        self.0
            .p2pk_keys
            .get_or_try_update(pin.revision(), |previous| self.extend_p2pk_keys(pin, previous))
    }

    /// Builds the keys of the published chain, so no request does the first build: one that comes meanwhile waits for it.
    /// Returns the number of hashes.
    pub fn warm_p2pk_keys(&self) -> Result<usize> {
        Ok(self.p2pk_keys(&self.indexer().pin())?.hashes.len())
    }

    /// `previous` for the pin when it holds the same keys, else extended to `pin`, or built whole
    /// when it isn't a prefix of the pin's chain.
    fn extend_p2pk_keys(
        &self,
        pin: &SafeLengths,
        previous: Option<&Arc<P2pkKeys>>,
    ) -> Result<Arc<P2pkKeys>> {
        let lengths = pin.lengths();
        let blockhash = &self.indexer().vecs().blocks.blockhash;
        let hash_at = |height: Height| blockhash.collect_one(height);
        let entry = |hashes| {
            Arc::new(P2pkKeys {
                hashes,
                covered: lengths,
                tip: pin.tip(),
            })
        };
        if let Some(keys) = previous.filter(|keys| keys.is_set_of(pin, hash_at)) {
            return Ok(entry(Arc::clone(&keys.hashes)));
        }
        let base = previous.filter(|keys| keys.is_prefix_of(lengths.height, hash_at));
        let covered = base.map_or_else(Lengths::default, |keys| keys.covered);
        let addrs = &self.indexer().vecs().addrs;
        let from = |output_type| usize::from(covered.to_type_index(output_type));
        let to = |output_type| usize::from(lengths.to_type_index(output_type));
        let mut fresh = Vec::with_capacity(
            2 * (to(OutputType::P2PK33) - from(OutputType::P2PK33) + to(OutputType::P2PK65)
                - from(OutputType::P2PK65)),
        );
        let mut push = |key: &[u8]| key_hashes(key, |hash| fresh.push(hash));
        addrs.p2pk33.bytes.for_each_range_at(
            from(OutputType::P2PK33),
            to(OutputType::P2PK33),
            |key| push(&key[..]),
        );
        addrs.p2pk65.bytes.for_each_range_at(
            from(OutputType::P2PK65),
            to(OutputType::P2PK65),
            |key| push(&key[..]),
        );
        Ok(entry(merged(base.map(|keys| &keys.hashes), fresh)))
    }
}

/// The `AddrHash` of each `p2pkh` address the key stored in a pay-to-key output can have: the key
/// compressed and uncompressed. A key that is not a point on the curve (a 65-byte `0x04` push
/// needs no valid `y`) is nobody's key and shows nothing.
fn key_hashes(key: &[u8], mut push: impl FnMut(u64)) {
    let Ok(key) = secp256k1::PublicKey::from_slice(key) else {
        return;
    };
    for form in [&key.serialize()[..], &key.serialize_uncompressed()[..]] {
        let p2pkh = AddressBytes::from(P2PKHBytes::from(
            &hash160::Hash::hash(form).as_byte_array()[..],
        ));
        push(*AddrHash::from(&p2pkh));
    }
}

/// `base` with `fresh` added, sorted and unique; `base` itself when `fresh` holds nothing new.
fn merged(base: Option<&Arc<[u64]>>, mut fresh: Vec<u64>) -> Arc<[u64]> {
    fresh.sort_unstable();
    fresh.dedup();
    let Some(base) = base else {
        return fresh.into();
    };
    fresh.retain(|hash| base.binary_search(hash).is_err());
    if fresh.is_empty() {
        return Arc::clone(base);
    }
    // Two sorted runs, disjoint: the stable sort merges them in one pass.
    let mut all = Vec::with_capacity(base.len() + fresh.len());
    all.extend_from_slice(base);
    all.extend(fresh);
    all.sort();
    all.into()
}
