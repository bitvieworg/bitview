use bitcoin::{Script, script::Instruction};
use bitview_api::BlockNotes;
use bitview_plugin_indexer::is_rune;
use bitview_primitives::{BlockHash, Height, OutputType, RawTx};

use super::header::HEADER_SIZE;
use crate::{Error, Query, ReadPin, Result};

/// The Runes protocol's tag for the token a transaction mints: its block, then its place there.
const MINT: u128 = 20;

impl Query {
    /// From the block's bytes, as the index keeps a note's length and protocol alone.
    pub(super) fn block_notes_at(&self, height: Height, hash: &BlockHash, pin: &ReadPin) -> Result<BlockNotes> {
        let (_, tx_count) = self.block_tx_range(height, pin)?;
        let block = self.block_raw_at_height(height, hash, pin)?;
        let mut rest = &block[HEADER_SIZE..];
        Self::read_block_tx_count(&mut rest, tx_count as u32)?;
        count(height, rest)
    }
}

/// Counts the notes of a block's transactions, `rest`.
fn count(height: Height, mut rest: &[u8]) -> Result<BlockNotes> {
    let mut counts = BlockNotes { height, notes: 0, rune_mint: 0, rune: 0, words: 0, text: 0, other: 0 };
    let mut data = Vec::new();
    while !rest.is_empty() {
        let tx = RawTx::parse_prefix(rest).ok_or(Error::Internal("Failed to decode a block's transaction"))?;
        rest = &rest[tx.total_size()..];
        let note = (tx.vouts().map(|output| Script::from_bytes(output.script_pubkey)))
            .find(|&script| OutputType::from(script) == OutputType::OpReturn);
        if let Some(note) = note.filter(|_| !tx.is_coinbase()) {
            counts.notes += 1;
            *kind(&mut counts, note, &mut data) += 1;
        }
    }
    Ok(counts)
}

/// The count `note` goes in. `data` is room for what it holds.
fn kind<'a>(counts: &'a mut BlockNotes, note: &Script, data: &mut Vec<u8>) -> &'a mut usize {
    if is_rune(note, counts.height) {
        // Its mark, `OP_13`, is no push.
        return if pushed(note, 2, data) && mints(data) { &mut counts.rune_mint } else { &mut counts.rune };
    }
    let text = pushed(note, 1, data) && !data.is_empty() && data.iter().all(|byte| matches!(byte, b' '..=b'~'));
    match text {
        true if data.contains(&b' ') => &mut counts.words,
        true => &mut counts.text,
        false => &mut counts.other,
    }
}

/// Puts what `script` pushes after its first `skipped` codes in `data`; false if there is anything but pushes.
fn pushed(script: &Script, skipped: usize, data: &mut Vec<u8>) -> bool {
    data.clear();
    script.instructions().skip(skipped).all(|instruction| {
        let Ok(Instruction::PushBytes(bytes)) = instruction else {
            return false;
        };
        data.extend_from_slice(bytes.as_bytes());
        true
    })
}

/// Whether a rune note mints, read as the protocol's reference (ord) reads it: pairs of a tag and a value, up to tag 0, and
/// nothing at all if a number is malformed.
fn mints(data: &[u8]) -> bool {
    let Some(numbers) = numbers(data) else {
        return false;
    };
    let mut token = (numbers.as_chunks().0.iter().take_while(|[tag, _]| *tag != 0))
        .filter(|[tag, _]| *tag == MINT)
        .map(|&[_, value]| value);
    let (Some(block), Some(tx)) = (token.next(), token.next()) else {
        return false;
    };
    block <= u64::MAX.into() && tx <= u32::MAX.into() && (block > 0 || tx == 0)
}

/// Numbers of up to 128 bits, seven to a byte, the lowest first, a set top bit saying that more follow.
fn numbers(data: &[u8]) -> Option<Vec<u128>> {
    let mut numbers = Vec::new();
    let (mut number, mut shift) = (0_u128, 0);
    for &byte in data {
        let bits = u128::from(byte & 0x7f);
        if shift > 126 || (shift == 126 && bits > 3) {
            return None;
        }
        number |= bits << shift;
        shift += 7;
        if byte & 0x80 == 0 {
            numbers.push(number);
            (number, shift) = (0, 0);
        }
    }
    (shift == 0).then_some(numbers)
}
