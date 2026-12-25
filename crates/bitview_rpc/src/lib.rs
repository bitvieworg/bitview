#![doc = include_str!("../README.md")]

mod auth;
mod connect_args;
mod endpoint;
mod rpc_client;

pub use auth::Auth;
pub use connect_args::ConnectArgs;
pub use rpc_client::{BlockSpends, Client, GetBlockHeaderVerbose, GetChainTip, MempoolObservation};
