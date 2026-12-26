use std::fmt;

use bitview_primitives::{Index, SeriesName, Txid};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use crate::{PageSize, RangeIndex, UnfinishedRow};

/// Which end of a series' values comes first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RankingOrder {
    #[default]
    Highest,
    Lowest,
}

impl fmt::Display for RankingOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Highest => "highest",
            Self::Lowest => "lowest",
        })
    }
}

/// Which rows are ranked, from which end, and how many are listed.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeriesRankingQuery {
    /// `highest` (default) or `lowest` first.
    #[serde(default)]
    pub order: RankingOrder,
    /// How many rows to list, 1 to 100 (default: 10).
    #[serde(default = "SeriesRankingQuery::default_limit", deserialize_with = "PageSize::from_url")]
    #[schemars(extend("examples" = [10, 100]))]
    pub limit: PageSize<100>,
    /// The first row ranked. Without it, the first with a value other than 0: what didn't exist yet was counted 0.
    #[serde(default)]
    pub start: Option<RangeIndex>,
    /// The row after the last one ranked. Without it, all to the latest.
    #[serde(default)]
    pub end: Option<RangeIndex>,
    /// A row whose own rank is wanted, listed or not: `977698`, a day, or `-1` for the last one ranked.
    #[serde(default)]
    pub at: Option<RangeIndex>,
}

impl SeriesRankingQuery {
    fn default_limit() -> PageSize<100> {
        PageSize::new(10)
    }
}

/// A row and its place among those ranked.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct RankedRow {
    /// 1 for the first. Rows of the same value share the rank of the first of them.
    pub rank: usize,
    /// Which row: a block's height, a period's first day, or its number.
    #[schemars(example = &409008)]
    pub row: Value,
    /// A block's time, or an epoch's first block's, UTC, as its miner wrote it; `null` where `row` is a date or a time, or a transaction.
    #[schemars(example = &"2016-04-26T14:15:22Z")]
    pub time: Option<String>,
    pub value: Number,
    /// The transaction behind the row: the row itself where rows are transactions, or, for a block's highest or lowest of
    /// something each transaction has (`tx_fee_max` of `tx_fee`), the block's first with that value, the coinbase only if
    /// no other has it.
    /// `null` for any other row, and for a fee of 0 in a block that has its coinbase alone.
    pub txid: Option<Txid>,
}

/// JSON response of `GET /api/series/{series}/{index}/ranking`: a series' highest or lowest rows.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = bitview_primitives::every_key_required)]
pub struct SeriesRanking {
    pub series: SeriesName,
    pub index: Index,
    pub order: RankingOrder,
    /// What a value measures, and how a period's blocks make one.
    pub unit: String,
    /// How many rows were ranked: those with a value.
    pub ranked: usize,
    /// The first of them, the earlier first where values are the same.
    pub rows: Vec<RankedRow>,
    /// The row asked for with `at`; `null` without it.
    pub at: Option<RankedRow>,
    /// The last row ranked, when its period isn't over: its next block can change its value. `null` when none is.
    pub unfinished: Option<UnfinishedRow>,
    /// How far off exchanges' prices a series made with Bitview's own price can be, and where it has no price yet; `null`
    /// when neither applies.
    pub note: Option<String>,
}
