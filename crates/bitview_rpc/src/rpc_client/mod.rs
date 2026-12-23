use std::sync::Arc;

use bitview_error::Result;

use crate::Auth;

mod block_spends;
mod http;
mod inner;
mod mempool_entry;
mod mempool_state;
mod methods;
mod responses;
mod rpc_call;
mod txid_array_parser;
mod wire;

pub use block_spends::BlockSpends;
pub use inner::ClientInner;
pub use mempool_state::{MempoolObservation, MempoolState};
pub use responses::{GetBlockHeaderVerbose, GetChainTip};

/// The target of the lines that say what a wait is for: `bitview_logger::NOW`, whose last message the server's address
/// answers with while it starts.
const NOW: &str = "now";

/// Bitcoin Core RPC client. Thread-safe and cheap to clone.
#[derive(Debug, Clone)]
pub struct Client(Arc<ClientInner>);

impl Client {
    pub fn new(url: &str, auth: Auth) -> Result<Self> {
        Ok(Self(Arc::new(ClientInner::new(url, auth)?)))
    }

    /// From here on a call that gets no answer is made again, for days, until it does. Before, it fails at once: the
    /// node may be elsewhere or want another login, which whoever looks for it finds out by looking again.
    pub fn insist(&self) {
        self.0.insist();
    }
}
