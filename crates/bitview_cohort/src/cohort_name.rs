use serde::Serialize;

/// Display names for a cohort with id (for storage/API), short (for charts), and long (for tooltips/labels)
#[derive(Clone, Copy, Serialize)]
pub struct CohortName {
    pub id: &'static str,
    pub(crate) short: &'static str,
    long: &'static str,
}

impl CohortName {
    pub(crate) const fn new(id: &'static str, short: &'static str, long: &'static str) -> Self {
        Self { id, short, long }
    }

    /// A `cohort_table!` member's names: its id is its field's name without the leading `_` that lets a field name start
    /// with a digit, as the `Traversable` derive keys it in the series tree.
    pub(crate) const fn from_field(field: &'static str, short: &'static str, long: &'static str) -> Self {
        let id = match field.as_bytes() {
            [b'_', ..] => field.split_at(1).1,
            _ => field,
        };
        Self::new(id, short, long)
    }

    pub(crate) const fn with_id(self, id: &'static str) -> Self {
        Self { id, ..self }
    }
}
