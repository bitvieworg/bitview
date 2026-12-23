use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The weight applied to a URPD's age bands: `none` (every satoshi counts once), or an estimate of how
/// much each band takes part in the economy at the time: `wakefulness` (Cointime's, the share of the
/// band's coin days already consumed; the distribution behind the `*_awake_*` series) or `mobility`
/// (Coinflow's, estimated from how often coins of the band's age have been spent; behind `*_mobile_*`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UrpdWeight {
    #[default]
    None,
    Wakefulness,
    Mobility,
}

impl fmt::Display for UrpdWeight {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(
            match self {
                Self::None => "none",
                Self::Wakefulness => "wakefulness",
                Self::Mobility => "mobility",
            },
            f,
        )
    }
}
