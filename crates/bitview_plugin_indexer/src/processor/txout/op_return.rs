use bitcoin::Script;
use bitview_primitives::{Bytes32, Height, OpReturnKind};

#[derive(Debug, Clone, Copy)]
pub struct Facts {
    pub kind: OpReturnKind,
    pub post_op_return_bytes: Bytes32,
}

pub fn analyze(script: &Script, height: Height) -> Facts {
    Facts {
        kind: OpReturnKind::of(script, height),
        post_op_return_bytes: Bytes32::from(script.len() - 1),
    }
}
