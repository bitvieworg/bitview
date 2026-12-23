use bitview_primitives::Index;

/// What a released id no longer answers, and what to ask for instead: an id that is gone, or a
/// series' own id where its periods are. Whoever still asks reads it in the error, on every way in.
/// A plugin declares its own beside the code that named the id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retired {
    /// The id asked for.
    pub name: String,
    /// What became of it and why, the words after the id: "is gone: it added up ..".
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
