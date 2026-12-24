use std::{collections::BTreeMap, fmt};

use bitview_primitives::{Address, Height};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Which of an address's payments come first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HistoryOrder {
    #[default]
    Newest,
    Oldest,
}

impl fmt::Display for HistoryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Newest => "newest",
            Self::Oldest => "oldest",
        })
    }
}

/// JSON response of `GET /api/address/{address}/history`: an address's payments, newest first, or oldest first with
/// `order=oldest`.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct AddressHistory {
    pub address: Address,
    /// The address's balance before the oldest row, in satoshis. `null` when it isn't known.
    #[schemars(required, example = &12_349_375)]
    pub opening_sat: Option<i64>,
    /// The address's balance after the newest row, in satoshis: `opening_sat` plus every `change_sat`. `null` when
    /// it isn't known.
    #[schemars(required, example = &14_598_743)]
    pub closing_sat: Option<i64>,
    /// Whether more rows of what was asked are left, older ones, or with `order=oldest` newer ones: ask again with
    /// `after_txid`, the last row's `txid`. Rows not in a block yet are all on one page: the first, or with `order=oldest`
    /// the last.
    pub more: bool,
    /// The name of each cell of a row.
    #[schemars(example = example_columns())]
    pub columns: Vec<String>,
    /// One row per transaction that pays the address or spends from it, in the order asked, its cells in the order of
    /// `columns`. `null` is no value, never zero.
    pub rows: Vec<Vec<Value>>,
    /// What each column holds, by its name.
    pub unit: BTreeMap<String, String>,
    /// The first rows, or with `order=oldest` the last, when their transactions aren't in a block yet: they can still
    /// change or go. `null` when every row is in a block.
    #[schemars(required)]
    pub unfinished: Option<UnfinishedRows>,
    /// How many payments not in a block yet are left out of the page they belong on: all of them when there are more than
    /// 100, else 0. (Those an `end` leaves out aren't counted.)
    pub waiting_left_out: usize,
    /// That payments not in a block yet are left out, when some are; how far off exchanges' prices Bitview's
    /// own can be, and where there is no price yet. Absent when none applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The rows not in a block yet.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnfinishedRows {
    /// How many: from the first row, or with `order=oldest` from the last.
    pub rows: usize,
    /// The time of the last block, which the other rows are counted to, UTC.
    #[schemars(example = &"2026-12-23T12:36:25Z")]
    pub until: String,
    /// The height of that block.
    pub height: Height,
}

fn example_columns() -> [&'static str; 7] {
    [
        "time",
        "height",
        "txid",
        "change_sat",
        "balance_sat",
        "price_usd_estimate",
        "change_usd_estimate",
    ]
}
