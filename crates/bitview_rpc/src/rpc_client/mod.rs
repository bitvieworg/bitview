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

/// Bitcoin Core RPC client. Thread-safe and cheap to clone.
#[derive(Debug, Clone)]
pub struct Client(Arc<ClientInner>);

impl Client {
    pub fn new(url: &str, auth: Auth) -> Result<Self> {
        Ok(Self(Arc::new(ClientInner::new(url, auth)?)))
    }
}
