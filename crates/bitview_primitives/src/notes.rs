//! Sentences that descriptions in several places share (`#[traversable(note = notes::PER_ADDRESS)]`), each written once.

/// For anything told apart by exposed and hidden: addresses, their supply or their flows. Its
/// figure is of the whole exposed supply, so it reads the same under a band, a type, a year or a flow. The search behind it, of
/// 12 December 2026, took P2PKH, P2SH and P2WPKH addresses (P2PK and P2TR count as exposed from their funding).
pub const PER_ADDRESS: &str = "Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses.";
