//! What a payment is, by the rules that tell it of a confirmed one.

use bitview_api::DayTxKind;
use bitview_primitives::{
    CoinjoinCandidate, Height, InscriptionMedia, OpReturnKind, OutputType, Transaction, TxOut, TxShape, inscriptions,
};

/// By number, as [`bitview_api::MempoolQueueBlock::tx_kind`] tells them.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TxKind {
    Plain,
    BatchPayout,
    Consolidation,
    Coinjoin,
    OpReturn,
    Token,
    InscriptionToken,
    InscriptionImage,
    InscriptionText,
    InscriptionAudio,
    InscriptionVideo,
    InscriptionOther,
}

impl TxKind {
    /// `height` is the block it can be in first.
    pub fn of(tx: &Transaction, height: Height) -> Self {
        let mut data = tx.output.iter().filter(|out| out.output_type() == OutputType::OpReturn).peekable();
        let op_return = data.peek().is_some();
        let token = data.any(|out| OpReturnKind::of(&out.script_pubkey, height).is_token());
        let mut inscriptions = (tx.input.iter())
            .filter(|txin| txin.prevout.as_ref().is_some_and(|spent| spent.output_type() == OutputType::P2TR))
            .flat_map(|txin| inscriptions(&txin.witness));
        let first = inscriptions.next();
        match (DayTxKind::first(token, first.is_some(), op_return), first) {
            (DayTxKind::Token, _) => Self::Token,
            (DayTxKind::Inscription, Some(first)) => {
                if first.is_token() || inscriptions.any(|other| other.is_token()) {
                    return Self::InscriptionToken;
                }
                match first.media() {
                    InscriptionMedia::Image => Self::InscriptionImage,
                    InscriptionMedia::Text => Self::InscriptionText,
                    InscriptionMedia::Audio => Self::InscriptionAudio,
                    InscriptionMedia::Video => Self::InscriptionVideo,
                    InscriptionMedia::Other => Self::InscriptionOther,
                }
            }
            (DayTxKind::OpReturn, _) => Self::OpReturn,
            _ => match TxShape::of(tx.input.len(), tx.output.len()) {
                TxShape::BatchPayout => Self::BatchPayout,
                TxShape::Consolidation => Self::Consolidation,
                TxShape::ManyToMany if is_coinjoin(tx) => Self::Coinjoin,
                TxShape::ManyToMany | TxShape::Other => Self::Plain,
            },
        }
    }
}

/// Of a transaction whose inputs' coins aren't all known, never.
fn is_coinjoin(tx: &Transaction) -> bool {
    let mut candidate = CoinjoinCandidate::new(tx.input.len() + tx.output.len());
    (tx.input.iter().map(|txin| txin.prevout.as_ref())).chain(tx.output.iter().map(Some)).all(|coin| {
        coin.is_some_and(|coin: &TxOut| {
            let address = coin.output_type().is_addr().then_some(&coin.script_pubkey);
            candidate.add(coin.value, address)
        })
    })
}
