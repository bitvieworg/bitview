use serde::Serialize;

use super::CohortName;

pub const TERM_NAMES: ByTerm<CohortName> = ByTerm {
    short: CohortName::new("sth", "STH", "Short Term Holders"),
    long: CohortName::new("lth", "LTH", "Long Term Holders"),
};

/// The two holder groups' names, as bindgen writes them out.
#[derive(Serialize)]
pub struct ByTerm<T> {
    pub short: T,
    pub long: T,
}
