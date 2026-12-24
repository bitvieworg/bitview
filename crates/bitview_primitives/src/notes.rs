//! Sentences that descriptions in several places share (`#[traversable(note = notes::PER_ADDRESS)]`), each written once.

/// For anything told apart by exposed and hidden: addresses, their supply or their flows. Its
/// figure is over all addresses, so it reads the same under a band, a type, a year or a flow.
pub const PER_ADDRESS: &str = "Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. Over all addresses, that left 2,832 BTC out of the exposed supply (0.04%) at block 979,786.";
