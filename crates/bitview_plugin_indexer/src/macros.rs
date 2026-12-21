/// Imports multiple items in parallel on the rayon pool (nested imports share its threads).
/// Each expression must return `Result<T>`.
macro_rules! parallel_import {
    ($($name:ident = $expr:expr),+ $(,)?) => {{
        $(let mut $name = None;)+
        rayon::scope(|s| {
            $(s.spawn(|_| $name = Some($expr));)+
        });
        ($($name.unwrap()?,)+)
    }};
}

/// Calls `$callback! { stored: [(Variant, field, IndexType, BytesType), ...], lazy: [(...), ...] }`
/// splitting the eight address storage types into those kept in `BytesVec` (`p2pk65`, `p2pk33`,
/// `p2tr`, `p2a`) and those derived lazily from `.blk` via PCO `first_txout` (`p2pkh`, `p2sh`,
/// `p2wpkh`, `p2wsh`).
macro_rules! with_indexer_addr_types {
    ($callback:ident) => {
        $callback! {
            stored: [
                (P2PK65, p2pk65, ::bitview_primitives::P2PK65AddressIndex, ::bitview_primitives::P2PK65Bytes),
                (P2PK33, p2pk33, ::bitview_primitives::P2PK33AddressIndex, ::bitview_primitives::P2PK33Bytes),
                (P2TR, p2tr, ::bitview_primitives::P2TRAddressIndex, ::bitview_primitives::P2TRBytes),
                (P2A, p2a, ::bitview_primitives::P2AAddressIndex, ::bitview_primitives::P2ABytes),
            ],
            lazy: [
                (P2PKH, p2pkh, ::bitview_primitives::P2PKHAddressIndex, ::bitview_primitives::P2PKHBytes),
                (P2SH, p2sh, ::bitview_primitives::P2SHAddressIndex, ::bitview_primitives::P2SHBytes),
                (P2WPKH, p2wpkh, ::bitview_primitives::P2WPKHAddressIndex, ::bitview_primitives::P2WPKHBytes),
                (P2WSH, p2wsh, ::bitview_primitives::P2WSHAddressIndex, ::bitview_primitives::P2WSHBytes),
            ],
        }
    };
}
