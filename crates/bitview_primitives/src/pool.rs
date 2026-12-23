#[cfg(feature = "schemars")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Date, Height, PoolSlug};

/// A name a pool went by, up to a block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct FormerPoolName {
    #[cfg_attr(feature = "schemars", schemars(example = &"BTC.com"))]
    pub name: String,
    /// The last block the pool signed as that, or the last before the day it `announced` its next name
    pub last_height: Height,
    /// The pool's announcement of its next name, where its blocks' own text doesn't date the change
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub announced: Option<PoolAnnouncement>,
}

/// Where a pool announced its new name.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct PoolAnnouncement {
    /// The day it did, in UTC
    pub date: Date,
    pub source: String,
}

#[derive(Debug)]
pub struct Pool {
    pub slug: PoolSlug,
    /// Today's name: a block's pool is named by [`Self::name_at`].
    pub name: &'static str,
    /// Oldest first
    pub former_names: Box<[FormerPoolName]>,
    /// What its series are of, leading their descriptions: "Uses blocks mined by Foundry USA."
    pub lead: &'static str,
    pub(crate) addrs: Box<[&'static str]>,
    pub(crate) tags: Box<[&'static str]>,
    /// Lowercase coinbase tags for case-insensitive matching
    pub(crate) tags_lowercase: Box<[String]>,
    pub(crate) link: &'static str,
}

impl Pool {
    /// The name the pool went by at `height`.
    pub fn name_at(&self, height: Height) -> &str {
        self.former_names.iter().find(|former| height <= former.last_height).map_or(self.name, |former| &former.name)
    }

    /// Known payout addresses for pool identification
    pub fn addrs(&self) -> &[&'static str] {
        &self.addrs
    }

    /// Coinbase tags used to identify blocks mined by this pool
    pub fn tags(&self) -> &[&'static str] {
        &self.tags
    }

    /// Pool website URL
    pub fn link(&self) -> &'static str {
        self.link
    }

    /// Pool ID matching mempool.space's `unique_id` field (0-indexed, raw pools-v2.json value)
    pub fn mempool_unique_id(&self) -> u8 {
        self.slug.into()
    }

    /// Pool ID matching mempool.space's `id` field (1-indexed)
    pub fn mempool_id(&self) -> u8 {
        self.mempool_unique_id() + 1
    }
}
