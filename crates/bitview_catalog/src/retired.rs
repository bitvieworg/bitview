use bitview_primitives::Index;

/// A series that no longer answers over a longer period, and what to ask for instead. Whoever still
/// asks reads it in the error, on every way in. A plugin declares its own beside the code that names
/// the series; an id that is gone is in `website/changes/names.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retired {
    /// The series' id.
    pub name: String,
    /// What became of it and why, the words after the id: "is by block only: ..".
    pub what: &'static str,
    /// What to ask for, best first: what it is ("the day's different addresses"), its series and
    /// its index.
    pub instead: Vec<(&'static str, String, Index)>,
}

impl Retired {
    /// The error's words after the id.
    pub fn answer(&self) -> String {
        let instead = self
            .instead
            .iter()
            .map(|(what, series, index)| format!("{what} (/api/series/{series}/{})", index.name()))
            .collect::<Vec<_>>()
            .join(" or ");
        format!("{}. Ask for {instead}.", self.what)
    }
}
