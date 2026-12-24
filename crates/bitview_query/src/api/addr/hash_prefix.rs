use std::ops::Bound;

use bitview_primitives::AddrHash;
use bitview_api::AddressHashPrefixMatches;
use bitview_primitives::Address;
use bitview_api::AddressOutputType;

use crate::{Error, Query, Result, check_bound};

const ADDR_HASH_PREFIX_MATCH_LIMIT: usize = 100;

impl Query {
    pub fn addr_hash_prefix_matches(
        &self,
        address_type: AddressOutputType,
        prefix: &str,
    ) -> Result<AddressHashPrefixMatches> {
        let addr_type = address_type.output_type();
        let prefix = AddrHashPrefix::parse(prefix)?;
        let pin = self.pin_safe_lengths()?;
        let stores = self.indexer().stores();
        let safe_type_index = pin.lengths().to_type_index(addr_type);
        let addr_readers = self.indexer().vecs().addrs.addr_readers();
        let mut matched = Vec::new();
        let mut truncated = false;

        for record in stores.addr_hash_range(addr_type, prefix.range)? {
            let (_, type_index) = record?;
            check_bound(&pin, type_index, safe_type_index)?;
            if type_index >= safe_type_index {
                continue;
            }
            if matched.len() == ADDR_HASH_PREFIX_MATCH_LIMIT {
                truncated = true;
                break;
            }
            matched.push(type_index);
        }

        let mut order: Vec<usize> = (0..matched.len()).collect();
        order.sort_unstable_by_key(|&i| matched[i]);
        let sorted: Vec<_> = order.iter().map(|&i| matched[i]).collect();
        let resolved = addr_readers.read_sorted(addr_type, &sorted);
        if resolved.len() != sorted.len() {
            return Err(Error::Internal("Indexed address bytes missing"));
        }

        let mut addresses: Vec<Option<Address>> = (0..matched.len()).map(|_| None).collect();
        for (pos, addr_bytes) in order.into_iter().zip(resolved) {
            let script = addr_bytes.to_script_pubkey();
            addresses[pos] = Some(
                Address::try_from((&script, addr_type))
                    .map_err(|_| Error::Internal("stored script is not an address"))?,
            );
        }
        let addresses: Vec<Address> = addresses
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(Error::Internal("Indexed address bytes missing"))?;

        Ok(AddressHashPrefixMatches {
            address_type,
            prefix: prefix.text,
            truncated,
            addresses,
        })
    }
}

struct AddrHashPrefix {
    text: String,
    /// The hashes starting with the prefix; an all-`f` prefix runs to the last hash.
    range: (Bound<AddrHash>, Bound<AddrHash>),
}

impl AddrHashPrefix {
    const MAX_NIBBLES: usize = u64::BITS as usize / 4;

    fn parse(prefix: &str) -> Result<Self> {
        let nibbles = prefix.len();
        if !(1..=Self::MAX_NIBBLES).contains(&nibbles)
            || !prefix.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(Self::parse_error());
        }

        let value = u64::from_str_radix(prefix, 16).map_err(|_| Self::parse_error())?;
        let shift = (Self::MAX_NIBBLES - nibbles) * 4;
        let factor = 1_u64 << shift;
        let lower = Bound::Included(AddrHash::new(value * factor));
        let upper = value
            .checked_add(1)
            .and_then(|value| value.checked_mul(factor))
            .map_or(Bound::Unbounded, |end| Bound::Excluded(AddrHash::new(end)));

        Ok(Self {
            text: prefix.to_owned(),
            range: (lower, upper),
        })
    }

    fn parse_error() -> Error {
        Error::InvalidParam(format!(
            "hash prefix must be 1 to {} lowercase hexadecimal characters",
            Self::MAX_NIBBLES
        ))
    }
}
