use bitview_primitives::Height;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A block's notes by kind: how many of its transactions carry an `OP_RETURN` output, the coinbase left out, and what sort
/// of note each is, by the first where it has several. `OP_RETURN` marks an output that only carries data; one followed by
/// anything but data is no note. Every note is in one of the five kinds
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct BlockNotes {
    pub height: Height,
    /// How many transactions carry a note
    pub notes: usize,
    /// Notes that mint a token: they ask for one more unit of a Runes token (Runes is a way of putting tokens on Bitcoin),
    /// whether or not any were left
    pub rune_mint: usize,
    /// Other notes of the Runes protocol: tokens sent or created
    pub rune: usize,
    /// Text with a space in it: only printable ASCII characters
    pub words: usize,
    /// Text without a space, as codes, addresses and orders to exchanges are: only printable ASCII characters
    pub text: usize,
    /// All others: bytes for a program, text in other characters, or nothing at all
    pub other: usize,
}
