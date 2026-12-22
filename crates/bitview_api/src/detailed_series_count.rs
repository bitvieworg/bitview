use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SeriesCount;

/// How many series there are, in all and by group.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct DetailedSeriesCount {
    #[serde(flatten)]
    pub total: SeriesCount,
    /// The same by group, the catalog's top level. A series several groups list counts as distinct in the first alone, so the groups' `distinct` add up to the total's
    pub by_db: BTreeMap<String, SeriesCount>,
}
