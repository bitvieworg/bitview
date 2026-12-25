use derive_more::Deref;

use crate::{BlockHash, Txid};

/// The first 8 bytes of a hash, packed as a `u64`. Both `From<&hash>` (via `from_le_bytes`) and
/// `StoreValue` (via `from_be_bytes`, inverse of the `to_be_bytes` writer) are host-independent so
/// on-disk keys are portable across architectures.
macro_rules! hash_prefix {
    ($(#[$meta:meta])* $name:ident($hash:ident)) => {
        $(#[$meta])*
        #[derive(Debug, Deref, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u64);

        impl From<$hash> for $name {
            #[inline]
            fn from(value: $hash) -> Self {
                Self::from(&value)
            }
        }

        impl From<&$hash> for $name {
            #[inline]
            fn from(value: &$hash) -> Self {
                Self(u64::from_le_bytes(
                    value.as_slice()[0..8].try_into().unwrap(),
                ))
            }
        }

        $crate::impl_store_value!($name, u64);
    };
}

hash_prefix!(
    /// First-8-bytes prefix of a block hash.
    BlockHashPrefix(BlockHash)
);
hash_prefix!(
    /// First-8-bytes prefix of a txid.
    TxidPrefix(Txid)
);
