mod strategy;

pub use strategy::{PackedPageValue, PackedStrategy};

use crate::{NoCache, ReadWriteCompressedVec};

/// A compressed vector whose pages use a domain-specific ANS-free packed encoding
/// ([`PackedPageValue`]) with zero chunk headers and prefix early-stop on point reads.
pub type PackedVec<I, T, C = NoCache> = ReadWriteCompressedVec<I, T, PackedStrategy<T>, C>;
