use bitcoin::{opcodes::all::OP_IF, script::Instruction};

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
