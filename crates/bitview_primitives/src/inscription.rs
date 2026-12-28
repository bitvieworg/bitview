use std::iter;

use bitcoin::{
    Witness,
    opcodes::all::{OP_IF, OP_PUSHNUM_1},
    script::Instruction,
    taproot::LeafVersion,
};

/// Finds an inscription's envelope in a tapscript walked one instruction at a time: `OP_FALSE OP_IF` and a push of "ord".
#[derive(Default)]
pub struct InscriptionEnvelope {
    /// How many of the three came last, one right after another.
    matched: u8,
}

impl InscriptionEnvelope {
    /// Takes the script's next instruction, and says whether an envelope opens with it: what follows is its content.
    #[inline]
    pub fn step(&mut self, instruction: Instruction<'_>) -> bool {
        self.matched = match (self.matched, instruction) {
            (1, Instruction::Op(OP_IF)) => 2,
            (2, Instruction::PushBytes(bytes)) if bytes.as_bytes() == b"ord" => 3,
            (_, Instruction::PushBytes(bytes)) if bytes.is_empty() => 1,
            _ => 0,
        };
        self.matched == 3
    }
}

/// What an inscription says of itself.
pub struct Inscription<'a> {
    /// The type its sender declares, whatever it holds: tag 1, the first of them.
    content_type: Option<&'a [u8]>,
    /// Its text, or as much of it as one push holds.
    text: Option<&'a [u8]>,
}

/// What an inscription is by the type its sender declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InscriptionMedia {
    Image,
    /// Text to read: plain or Markdown. A page or a script is none.
    Text,
    Audio,
    Video,
    /// Any other type, a broken one, or none.
    Other,
}

/// The inscriptions in the script that `witness`, a Taproot spend's, shows, read up to the first instruction that doesn't
/// parse.
pub fn inscriptions(witness: &Witness) -> impl Iterator<Item = Inscription<'_>> {
    let leaf = witness.taproot_leaf_script().filter(|leaf| leaf.version == LeafVersion::TapScript);
    let mut instructions = leaf.into_iter().flat_map(|leaf| leaf.script.instructions().map_while(Result::ok));
    let mut envelope = InscriptionEnvelope::default();
    iter::from_fn(move || {
        instructions.find(|&instruction| envelope.step(instruction))?;
        Some(Inscription::read(instructions.clone()))
    })
}

impl<'a> Inscription<'a> {
    /// `content` is what follows the envelope's "ord": tags and their values stand in pairs until an empty push where a tag
    /// would stand, and the push after that is the text.
    fn read(content: impl Iterator<Item = Instruction<'a>>) -> Self {
        let mut pushes = content.map_while(|instruction| match instruction {
            Instruction::PushBytes(bytes) => Some(bytes.as_bytes()),
            Instruction::Op(OP_PUSHNUM_1) => Some(&[1]),
            // Another number, which only has to show that it isn't empty.
            Instruction::Op(_) => instruction.script_num().map(|_| b"n".as_slice()),
        });
        let (mut content_type, mut text) = (None, None);
        while let Some(tag) = pushes.next() {
            let value = pushes.next();
            if tag.is_empty() {
                text = value;
                break;
            }
            if tag == [1] {
                content_type = content_type.or(value);
            }
        }
        Self { content_type, text }
    }

    pub fn media(&self) -> InscriptionMedia {
        let whole = self.content_type.unwrap_or_default();
        let media = whole.split(|&byte| byte == b';').next().unwrap_or_default().trim_ascii().to_ascii_lowercase();
        match &*media {
            b"text/plain" | b"text/markdown" => InscriptionMedia::Text,
            media if media.starts_with(b"image/") => InscriptionMedia::Image,
            media if media.starts_with(b"audio/") => InscriptionMedia::Audio,
            media if media.starts_with(b"video/") => InscriptionMedia::Video,
            _ => InscriptionMedia::Other,
        }
    }

    /// Whether its text is written as a token's, as BRC-20's are: it starts with `{` and holds the keys `"p"` and `"tick"`,
    /// each followed by a colon, white space aside. What it says isn't judged, nor whether it is valid JSON.
    pub fn is_token(&self) -> bool {
        let text = self.text.unwrap_or_default();
        if !text.trim_ascii_start().starts_with(b"{") {
            return false;
        }
        let (mut before, mut p, mut tick) = (&b""[..], false, false);
        for part in text.split(|&byte| byte == b'"') {
            if part.trim_ascii_start().starts_with(b":") {
                p |= before == b"p";
                tick |= before == b"tick";
            }
            before = part;
        }
        p && tick
    }
}
