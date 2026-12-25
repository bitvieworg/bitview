use std::sync::Arc;

use bitview_primitives::{Accumulation, Index, SeriesName};
use bitview_traversable::{Blocks, PeriodRule, Statistic, Window};

use super::SeriesEntry;

pub(super) struct Series<'a> {
    entries: Vec<SeriesEntry<'a>>,
    pub(super) description: Option<Arc<str>>,
    /// Its metadata's, set at the registry's build.
    pub(super) accumulation: Accumulation,
    /// Its metadata's ([`ResolvedSeriesInfo::blocks`](super::ResolvedSeriesInfo::blocks)).
    pub(super) period: Option<PeriodRule>,
    /// What its metadata says is measured, in place of its value type's.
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

    /// What each value is taken over; `None` for one that its row's blocks alone say.
    pub(super) fn window(&self) -> Option<Window> {
        let is_total = self.accumulation == Accumulation::Cumulative;
        self.window.or(is_total.then_some(Window::Chain))
    }

    /// `measure`, then which figure of which blocks each value is, for one that isn't its row's blocks' alone.
    pub(super) fn unit(&self, measure: &str) -> String {
        let figure = match self.statistic {
            None => String::new(),
            Some(Statistic::Change) => " Change".to_owned(),
            Some(Statistic::Average) => " Average per block".to_owned(),
            Some(Statistic::Median) => " The median block's".to_owned(),
            Some(Statistic::Lowest) => " The lowest block's".to_owned(),
            Some(Statistic::Highest) => " The highest block's".to_owned(),
            Some(Statistic::Percentile(percent)) => format!(" The {percent}th-percentile block's"),
            Some(Statistic::Said(figure)) => format!(" {figure}"),
        };
        let over = match self.window() {
            None if figure.is_empty() => return measure.to_owned(),
            None => String::new(),
            Some(Window::Chain) => {
                let since = if figure.is_empty() { " Since" } else { " since" };
                format!("{since} the first {}", if self.is_priced() { "price" } else { "block" })
            }
            Some(Window::Days(days)) => {
                let over = if figure.is_empty() { " Over" } else { " over" };
                if days == 1 { format!("{over} 24 hours") } else { format!("{over} {days} days") }
            }
        };
        // A period's own blocks take the window's place once there are more of them.
        let is_whole = self.period.is_some_and(|rule| rule.blocks == Blocks::All);
        let or_row = if is_whole && matches!(self.window(), Some(Window::Days(_))) {
            ", or the whole period where that is longer"
        } else {
            ""
        };
        format!("{measure}{figure}{over}{or_row}.")
    }

    /// Whether its values rest on the BTC/USD price: a dollar type's do and no other's, unless its metadata says
    /// otherwise.
    pub(super) fn is_priced(&self) -> bool {
        self.priced.unwrap_or_else(|| self.is_in_dollars())
    }

    fn is_in_dollars(&self) -> bool {
        self.entries.iter().any(|entry| {
            matches!(
                entry.vec.value_type_name(),
                "Dollars" | "Cents" | "CentsSigned" | "CentsFract" | "OHLCDollars" | "OHLCCents"
            )
        })
    }

    /// What rests on the price is null in the rows without one, never made up from the missing
    /// price.
    pub(super) fn leave_unpriced_out(&mut self) {
        if !self.is_priced() {
            return;
        }
        // A dollar value over a window is null by itself until the window is priced, to the block.
        // Some are for sooner, on purpose: the lowest, highest and average over the priced blocks
        // there are.
        let window = self.window.filter(|_| !self.is_in_dollars());
        for entry in &mut self.entries {
            entry.null_rows = bitview_vecs::unpriced_rows(entry.index, window);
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
            .filter(|entry| entry.vec.nullable() || entry.null_rows > 0)
            .map(|entry| entry.index)
    }

    /// The indexes with null rows that their value type doesn't tell of.
    pub(super) fn missing(&self) -> impl Iterator<Item = Index> + '_ {
        self.entries
            .iter()
            .filter(|entry| entry.null_rows > 0 && !entry.vec.nullable())
            .map(|entry| entry.index)
    }

    pub(super) fn first(&self) -> Option<&SeriesEntry<'a>> {
        self.entries.first()
    }
}
