use std::sync::Arc;

use bitview_primitives::{Accumulation, Index, SeriesName};
use bitview_traversable::{PeriodRule, Statistic, Window};

use super::SeriesEntry;

pub(super) struct Series<'a> {
    entries: Vec<SeriesEntry<'a>>,
    pub(super) description: Option<Arc<str>>,
    /// Its metadata's, set at the registry's build.
    pub(super) accumulation: Accumulation,
    /// Its metadata's ([`ResolvedSeriesInfo::blocks`](super::ResolvedSeriesInfo::blocks)).
    pub(super) period: Option<PeriodRule>,
    /// Its metadata's unit, in place of its value type's.
    pub(super) unit: Option<Arc<str>>,
    /// Its metadata's ([`ResolvedSeriesInfo::window`](super::ResolvedSeriesInfo::window)).
    pub(super) window: Option<Window>,
    /// Its metadata's.
    pub(super) statistic: Option<Statistic>,
    /// Whether its metadata says its values rest on the price, or don't ([`Self::is_priced`]).
    pub(super) priced: Option<bool>,
    /// The aliases answering as this id, sorted, set at the registry's build.
    pub(super) aliases: Box<[SeriesName]>,
}

impl Default for Series<'_> {
    /// Before its metadata, which a series may not have: the undeclared accumulation.
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            description: None,
            accumulation: Accumulation::UNDECLARED,
            period: None,
            unit: None,
            window: None,
            statistic: None,
            priced: None,
            aliases: Box::default(),
        }
    }
}

impl<'a> Series<'a> {
    /// Each index is inserted once.
    pub(super) fn insert(&mut self, entry: SeriesEntry<'a>) {
        let position = self.entries.partition_point(|e| e.index < entry.index);
        debug_assert!(
            self.entries
                .get(position)
                .is_none_or(|e| e.index != entry.index),
            "Duplicate series index {:?}",
            entry.index
        );
        self.entries.insert(position, entry);
    }

    /// Whether its values rest on the BTC/USD price: a dollar type's do and no other's, unless its metadata says
    /// otherwise.
    pub(super) fn is_priced(&self) -> bool {
        self.priced.unwrap_or_else(|| {
            self.entries.iter().any(|entry| {
                matches!(
                    entry.vec.value_type_name(),
                    "Dollars" | "Cents" | "CentsSigned" | "CentsFract" | "OHLCDollars" | "OHLCCents"
                )
            })
        })
    }

    /// On a chain without a price, every value that rests on it is null, never made up from the
    /// missing price. An index whose type has no null serves no rows.
    pub(super) fn leave_prices_out(&mut self) {
        if !self.is_priced() {
            return;
        }
        for entry in &mut self.entries {
            entry.null_values = entry.vec.nullable();
            entry.available &= entry.null_values;
        }
    }

    pub(super) fn get(&self, index: Index) -> Option<&SeriesEntry<'a>> {
        self.entries
            .binary_search_by_key(&index, |entry| entry.index)
            .ok()
            .map(|position| &self.entries[position])
    }

    pub(super) fn indexes(&self) -> impl Iterator<Item = Index> + '_ {
        self.entries.iter().map(|entry| entry.index)
    }

    /// The indexes whose values can be null.
    pub(super) fn nullable(&self) -> impl Iterator<Item = Index> + '_ {
        self.entries
            .iter()
            .filter(|entry| entry.vec.nullable())
            .map(|entry| entry.index)
    }

    pub(super) fn first(&self) -> Option<&SeriesEntry<'a>> {
        self.entries.first()
    }
}
