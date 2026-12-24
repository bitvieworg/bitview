use std::borrow::Cow;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The Catalog's front: every series Bitview has, on a few sheets.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Catalog {
    /// How many series there are in all
    pub count: usize,
    /// In the order they are shown
    pub sheets: Vec<CatalogCover>,
}

/// A sheet as the front shows it, closed.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CatalogCover {
    /// Its name; `/api/catalog/{sheet}` takes it in lower case
    pub name: Cow<'static, str>,
    /// How many series are on it
    pub count: usize,
    /// The id of the series that stands for it
    pub face: Cow<'static, str>,
}

/// A sheet of the Catalog: its series, gathered into figures.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CatalogSheet {
    pub name: Cow<'static, str>,
    /// What the series of a figure differ by, one list of words each. Figures and series name a word by its place in all
    /// these lists laid end to end, counted from 0
    pub choices: Vec<CatalogChoice>,
    pub groups: Vec<CatalogGroup>,
}

/// One thing to choose, such as over what time or whose coins.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CatalogChoice {
    pub name: Cow<'static, str>,
    pub words: Vec<Cow<'static, str>>,
}

/// Figures that stand together under a few words.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CatalogGroup {
    /// Empty for the figures a sheet begins with
    pub name: Cow<'static, str>,
    /// The ones people ask for most first, as of the release
    pub figures: Vec<CatalogFigure>,
}

/// Series that measure the same thing, and differ only by what they are a choice of. Its id is its first series': the
/// plainest one, of the whole where there is one.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CatalogFigure {
    pub name: String,
    /// What it is, in a sentence
    pub description: String,
    /// Whether its first series has values by date
    pub dated: bool,
    /// The words all its series share
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<u16>,
    /// Each series' id and the words of its own, the plainest first
    pub series: Vec<(String, Vec<u16>)>,
}
