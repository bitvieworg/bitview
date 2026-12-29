use std::sync::Arc;

use bitview_api::SeriesInfo;
#[cfg(feature = "full-api")]
use bitview_api::UnfinishedRow;
use bitview_primitives::{Accumulation, Index, SeriesName};
use bitview_traversable::{Blocks, PeriodRule, Statistic, Window};

use super::SeriesEntry;
#[cfg(feature = "full-api")]
use crate::series::sentence::is_within_a_day;

/// One id at every index it is served at, and what its metadata says of it.
pub struct Series<'a> {
    entries: Vec<SeriesEntry<'a>>,
    pub(super) description: Option<Arc<str>>,
    /// Its metadata's, set at the registry's build.
    pub(super) accumulation: Accumulation,
    /// How its periods' blocks make a row.
    pub(super) period: Option<PeriodRule>,
    /// What its values measure, by itself, before [`Self::unit`] says how: its metadata's, else its value type's.
    pub(crate) measure: Option<Arc<str>>,
    /// Its metadata's ([`Self::window`]).
    pub(super) window: Option<Window>,
    /// Which figure of its window's blocks each of its values is; `None` for what they make together.
    pub(crate) statistic: Option<Statistic>,
    /// Whether its metadata says its values rest on the price, or don't ([`Self::is_priced`]).
    pub(super) priced: Option<bool>,
    /// The price plugin's: the price of its row's blocks, and of no older ones.
    #[cfg(feature = "full-api")]
    pub(crate) is_price: bool,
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
            measure: None,
            window: None,
            statistic: None,
            priced: None,
            #[cfg(feature = "full-api")]
            is_price: false,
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
    pub(crate) fn window(&self) -> Option<Window> {
        let is_total = self.accumulation == Accumulation::Cumulative;
        self.window.or(is_total.then_some(Window::Chain))
    }

    /// Which of its row's blocks each of its values is of: without periods, a row is one block, all of it.
    #[cfg(feature = "full-api")]
    pub(crate) fn blocks(&self) -> Blocks {
        self.period.map_or(Blocks::All, |rule| rule.blocks)
    }

    /// How many of `total` rows of `index` the next block leaves as they are: all, but for an unfinished one that is of
    /// all of its period's blocks. One read at the period's last block has a value to compare, though the next block can
    /// change it. So has one over a window, within a day alone: over a month, the hash rate is of all the month's blocks.
    #[cfg(feature = "full-api")]
    pub(crate) fn whole_rows(&self, index: Index, total: usize, unfinished: Option<&UnfinishedRow>) -> usize {
        let is_whole = matches!(self.blocks(), Blocks::First | Blocks::Last)
            || (self.window().is_some() && is_within_a_day(index));
        total - usize::from(!is_whole && unfinished.is_some())
    }

    /// What its values measure and, for one that isn't its row's blocks' alone, which figure of which blocks:
    /// `Transactions. Change over 30 days.`
    pub(super) fn unit(&self) -> Option<String> {
        let measure = self.measure.as_ref()?;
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
            None if figure.is_empty() => return Some(measure.to_string()),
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
        Some(format!("{measure}{figure}{over}{or_row}."))
    }

    /// Its unit and what a row of `index` holds: how a period's blocks make one, or that a block's is its own. One served by
    /// block alone has no period's rule to tell it by, and a block's median time is of eleven: its unit says all there is.
    pub(crate) fn row_unit(&self, index: Index) -> String {
        let rule = if index == Index::Height {
            self.period.map(|rule| {
                let is_its_own = self.window().is_none() && rule.blocks == Blocks::All;
                if is_its_own { "Each row: that block alone." } else { "Each row: the value at that block." }.to_owned()
            })
        } else {
            self.period.filter(|_| index.is_period()).map(|rule| rule.row_sentence())
        };
        let parts = [self.unit(), rule];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    pub fn info(&self) -> SeriesInfo {
        SeriesInfo {
            description: self.description.clone(),
            indexes: self.indexes().collect(),
            nullable: self.nullable().collect(),
            value_type: self.value_type().into(),
            unit: self.unit().map(Arc::from),
            accumulation: self.accumulation,
            aliases: self.aliases.to_vec(),
        }
    }

    /// Whether its values rest on the BTC/USD price: a dollar type's do and no other's, unless its metadata says
    /// otherwise.
    pub(crate) fn is_priced(&self) -> bool {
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
    fn nullable(&self) -> impl Iterator<Item = Index> + '_ {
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

    pub(super) fn value_type(&self) -> &'static str {
        self.first().expect("a series has an index").vec.value_type_name()
    }

    pub(super) fn first(&self) -> Option<&SeriesEntry<'a>> {
        self.entries.first()
    }
}
