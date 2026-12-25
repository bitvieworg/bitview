#![doc = include_str!("../README.md")]

#[cfg(feature = "bitcoin")]
use bitcoin::consensus::encode::Error as EncodeError;
#[cfg(feature = "bitcoin")]
use bitcoin::consensus::encode::FromHexError;
#[cfg(feature = "bitcoin")]
use bitcoin::hex::HexToArrayError;
#[cfg(feature = "fjall")]
use fjall::Error as FjallError;
#[cfg(feature = "jiff")]
use jiff::Error as JiffError;
#[cfg(feature = "rpc")]
use serde::Deserialize;
#[cfg(feature = "serde_json")]
use serde_json::Error as SerdeJsonError;
#[cfg(feature = "rpc")]
use serde_json::value::RawValue;
#[cfg(feature = "rpc")]
use std::fmt;
use std::{borrow::Cow, io, panic::Location, path::{Path, PathBuf}, result::Result as StdResult};

use thiserror::Error;

#[cfg(feature = "tokio")]
use tokio::task::JoinError;
#[cfg(feature = "vecdb")]
use vecdb::Error as VecdbError;
#[cfg(feature = "vecdb")]
use vecdb::{RawDBError, ShuttingDown};

pub type Result<T> = StdResult<T, Error>;

/// In plugin code, a missing value fails the computation with an error naming the caller's file
/// and line instead of a panic, which aborts the process (`panic = "abort"`).
pub trait OptionData<T> {
    fn data(self) -> Result<T>;
}

impl<T> OptionData<T> for Option<T> {
    #[track_caller]
    #[inline]
    fn data(self) -> Result<T> {
        match self {
            Some(value) => Ok(value),
            None => Err(Error::DataUnavailable(Location::caller())),
        }
    }
}

/// Names the file an I/O failure was about: the system's text alone ("Permission denied (os
/// error 13)") doesn't say which.
pub trait IoAt<T> {
    fn at(self, path: &Path) -> Result<T>;
}

impl<T> IoAt<T> for io::Result<T> {
    fn at(self, path: &Path) -> Result<T> {
        self.map_err(|error| Error::from(error).context(path.display().to_string()))
    }
}

/// Joins what two sides of parallel work answered. When both ended early, the left one's error,
/// unless that is a shutdown's stop and the right side failed: a stop never hides a failure.
pub fn both<A, B>(left: Result<A>, right: Result<B>) -> Result<(A, B)> {
    match (left, right) {
        (Ok(left), Ok(right)) => Ok((left, right)),
        (Err(stop), Err(error)) if stop.is_shutdown() => Err(error),
        (Err(error), _) | (_, Err(error)) => Err(error),
    }
}

/// The error object of a node's JSON-RPC answer.
#[cfg(feature = "rpc")]
#[derive(Debug, Deserialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    pub data: Option<Box<RawValue>>,
}

#[cfg(feature = "rpc")]
impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "RPC error response: {self:?}")
    }
}

/// Where a read found the state updating (a 503): the guard that answered so, logged beside the
/// request. Made only by [`Updating::here`], so every such error names its site.
#[derive(Debug, Clone, Copy)]
pub struct Updating(&'static Location<'static>);

impl Updating {
    /// The caller's location. Call it (or an error's `updating`) directly, or from a closure:
    /// passed as a function (`ok_or_else(Error::updating)`), it reports a location in `core`.
    #[track_caller]
    #[inline]
    pub fn here() -> Self {
        Self(Location::caller())
    }

    pub fn location(self) -> &'static Location<'static> {
        self.0
    }
}

/// The disk lacks room for what comes next, told before that takes any.
#[derive(Debug, Error)]
#[error("{why} {} GB free on the disk", .bytes.div_ceil(1_000_000_000))]
pub struct NoRoom {
    /// What needs the room, for whoever runs the server, up to where the number follows.
    pub why: &'static str,
    /// The free bytes it can begin with.
    pub bytes: u64,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    IO(#[from] io::Error),

    #[error("opening storage at {path}: {source}{}", if .source.is_lock_error() || .source.is_data_error() {
        ""
    } else {
        ". This error does not trigger a rebuild. Check permissions and disk health, then restart"
    })]
    OpeningStorage {
        path: PathBuf,
        source: Box<Error>,
    },

    /// What was running, or the file it was about, when `source` stopped it (a plugin's compute,
    /// a commit, a path).
    #[error("{what}: {source}")]
    Context {
        what: Cow<'static, str>,
        source: Box<Error>,
    },

    /// The node answered an RPC call with an error.
    #[cfg(feature = "rpc")]
    #[error("{0}")]
    Rpc(RpcError),

    /// An RPC call that failed otherwise: in transport, or on an answer that doesn't read or
    /// doesn't match its request.
    #[cfg(feature = "rpc")]
    #[error("{0}")]
    RpcFailed(String),

    #[cfg(feature = "jiff")]
    #[error(transparent)]
    Jiff(#[from] JiffError),

    #[cfg(feature = "fjall")]
    #[error(transparent)]
    Fjall(#[from] FjallError),

    #[cfg(feature = "vecdb")]
    #[error(transparent)]
    VecDB(#[from] VecdbError),

    #[cfg(feature = "bitcoin")]
    #[error(transparent)]
    BitcoinConsensusEncode(#[from] EncodeError),

    #[cfg(feature = "bitcoin")]
    #[error(transparent)]
    BitcoinHexError(#[from] FromHexError),

    #[cfg(feature = "bitcoin")]
    #[error(transparent)]
    BitcoinHexToArrayError(#[from] HexToArrayError),

    #[cfg(feature = "serde_json")]
    #[error(transparent)]
    SerdeJSON(#[from] SerdeJsonError),

    #[cfg(feature = "tokio")]
    #[error(transparent)]
    TokioJoin(#[from] JoinError),

    #[error("Wrong length, expected: {expected}, received: {received}")]
    WrongLength { expected: usize, received: usize },

    #[error("Wrong address type")]
    WrongAddrType,

    #[error("Date is outside the supported index range")]
    UnindexableDate,

    #[error("Invalid address")]
    InvalidAddress,

    #[error("Invalid network")]
    InvalidNetwork,

    #[error("State is updating")]
    StateUpdating(Updating),

    #[error("Unsupported type ({0})")]
    UnsupportedType(String),

    #[error("{0}")]
    NotFound(String),

    #[error("{0}")]
    OutOfRange(Cow<'static, str>),

    #[error("{0}")]
    Parse(String),

    /// Stored data failed an owner-level consistency check and must be rebuilt.
    #[error("Invalid data: {0}")]
    InvalidData(&'static str),

    #[error("Internal error: {0}")]
    Internal(&'static str),

    /// A value the code needed was missing: [`OptionData::data`] at this site.
    #[error("data unavailable at {0}")]
    DataUnavailable(&'static Location<'static>),

    #[error(transparent)]
    NoRoom(#[from] NoRoom),

    /// The node is there and doesn't serve yet: it loads, syncs or has too much to answer.
    #[error("{0}")]
    NodeNotReady(String),

    #[error(
        "Bitcoin Core rejected the RPC credentials (check rpcuser and rpcpassword, or the cookie file)"
    )]
    RpcAuthFailed,

    #[error(
        "Bitcoin Core refused this RPC request (check rpcallowip, or rpcwhitelist for this user)"
    )]
    RpcForbidden,

    /// The node refused a submitted transaction (policy or consensus); the reason is the node's.
    #[error("{0}")]
    TxRejected(String),

    #[error("Data without a version marker at {path:?}")]
    MissingVersion { path: PathBuf },

    #[error("Version mismatch at {path:?}: expected {expected}, found {found}")]
    VersionMismatch {
        path: PathBuf,
        expected: usize,
        found: usize,
    },
}

/// Raw database errors go through vecdb's, which owns their lock and corruption classification.
#[cfg(feature = "vecdb")]
impl From<RawDBError> for Error {
    #[inline]
    fn from(error: RawDBError) -> Self {
        Self::VecDB(error.into())
    }
}

/// The end of a computation a shutdown stopped, through vecdb's error for the same reason.
#[cfg(feature = "vecdb")]
impl From<ShuttingDown> for Error {
    #[inline]
    fn from(stop: ShuttingDown) -> Self {
        Self::VecDB(stop.into())
    }
}

impl Error {
    /// Whether the work was stopped by a shutdown, not by a failure: never logged as one.
    pub fn is_shutdown(&self) -> bool {
        match self {
            Error::Context { source, .. } => source.is_shutdown(),
            #[cfg(feature = "vecdb")]
            Error::IO(error) => error.get_ref().is_some_and(|inner| inner.is::<ShuttingDown>()),
            #[cfg(feature = "vecdb")]
            Error::VecDB(VecdbError::ShuttingDown(_)) => true,
            _ => false,
        }
    }

    /// Names the storage being opened while preserving the engine's recovery classification.
    pub fn opening_storage(self, path: &Path) -> Self {
        Self::OpeningStorage {
            path: path.to_owned(),
            source: Box::new(self),
        }
    }

    /// Names what was running while preserving the recovery classification.
    pub fn context(self, what: impl Into<Cow<'static, str>>) -> Self {
        Self::Context {
            what: what.into(),
            source: Box::new(self),
        }
    }

    /// [`Error::StateUpdating`] at the caller's location ([`Updating::here`]).
    #[track_caller]
    #[inline]
    pub fn updating() -> Self {
        Self::StateUpdating(Updating::here())
    }

    /// The room on disk that whatever failed waits for, if that is why.
    pub fn no_room(&self) -> Option<&NoRoom> {
        match self {
            Error::OpeningStorage { source, .. } | Error::Context { source, .. } => {
                source.no_room()
            }
            Error::NoRoom(room) => Some(room),
            _ => None,
        }
    }

    /// Returns true if this error is due to a file lock (another process has the database open).
    /// Lock errors are transient and should not trigger data deletion.
    pub fn is_lock_error(&self) -> bool {
        match self {
            Error::OpeningStorage { source, .. } | Error::Context { source, .. } => {
                source.is_lock_error()
            }
            #[cfg(feature = "vecdb")]
            Error::VecDB(e) => e.is_lock_error(),
            #[cfg(feature = "fjall")]
            Error::Fjall(FjallError::Locked) => true,
            _ => false,
        }
    }

    /// Returns true if this error indicates data corruption or version incompatibility.
    /// These errors may require resetting/deleting the data to recover.
    pub fn is_data_error(&self) -> bool {
        match self {
            Error::OpeningStorage { source, .. } | Error::Context { source, .. } => {
                source.is_data_error()
            }
            #[cfg(feature = "vecdb")]
            Error::VecDB(e) => e.is_data_error(),
            #[cfg(feature = "fjall")]
            Error::Fjall(e) => e.is_data_error(),
            Error::VersionMismatch { .. } | Error::MissingVersion { .. } | Error::InvalidData(_) => true,
            _ => false,
        }
    }
}
