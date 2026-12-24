use std::borrow::Cow;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{ServerVersion, SyncStatus};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct Health {
    pub status: HealthStatus,
    #[schemars(extend("const" = "bitview"))]
    pub service: Cow<'static, str>,
    pub version: ServerVersion,
    /// Current server time (ISO 8601)
    #[schemars(extend("format" = "date-time"))]
    pub timestamp: String,
    /// Server start time (ISO 8601)
    #[schemars(extend("format" = "date-time"))]
    pub started_at: String,
    /// Uptime in seconds
    pub uptime_seconds: u64,
    pub served: Served,
    #[serde(flatten)]
    pub sync: SyncStatus,
}

/// The answers the server gave since it started, counted in its memory alone. Between two readings with the same
/// `started_at`, the difference is what it answered meanwhile.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct Served {
    /// Answers to requests of any kind, pages and errors included. Of an assistant's calls through `/mcp`, the requests they
    /// make are counted, not the calls.
    pub answers: u64,
    /// Those of them that failed, with a status of 500 or more
    pub failed: u64,
    /// The middle answer of the last minute, in milliseconds, within about 6%: half took less, half more. From the request's
    /// arrival to the start of its answer; `null` when there was none
    pub median_ms: Option<f64>,
}

/// The server's health: `healthy` whenever it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
}
