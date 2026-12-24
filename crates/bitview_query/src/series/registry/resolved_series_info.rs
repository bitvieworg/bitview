use std::sync::Arc;

use bitview_api::SeriesInfo;
#[cfg(feature = "full-api")]
use bitview_api::UnfinishedRow;
use bitview_primitives::{Index, SeriesName};
#[cfg(feature = "full-api")]
use bitview_traversable::Statistic;
use bitview_traversable::{Blocks, Window};

use super::{SeriesRegistry, series::Series};
#[cfg(feature = "full-api")]
use crate::series::sentence::is_within_a_day;

/// Borrowed metadata resolution; materialize the response only when needed.
pub struct ResolvedSeriesInfo<'a> {
    series: &'a Series<'a>,
    value_type: &'static str,
    /// What is measured, before [`Self::unit`] says how.
    measure: Option<&'a Arc<str>>,
}

impl SeriesRegistry<'_> {
    pub(crate) fn resolve_series_info(
        &self,
        series: &SeriesName,
    ) -> Option<ResolvedSeriesInfo<'_>> {
        let series = self.series(series.as_str())?;
        let value_type = series.first()?.vec.value_type_name();
        let measure = series.unit.as_ref().or_else(|| self.units.get(value_type));
        Some(ResolvedSeriesInfo {
            series,
            value_type,
            measure,
        })
    }
}

/// What a sentence of one of its values says of the series.
#[cfg(feature = "full-api")]
impl ResolvedSeriesInfo<'_> {
    /// Whether its values rest on the BTC/USD price.
    pub(crate) fn is_priced(&self) -> bool {
        self.series.is_priced()
    }

    /// Which of its row's blocks each of its values is of: without periods, a row is one block, all of it.
    pub(crate) fn blocks(&self) -> Blocks {
        self.series.period.map_or(Blocks::All, |rule| rule.blocks)
    }

    /// What its values measure, by itself, for a text that says the rest.
    pub(crate) fn measure(&self) -> Option<&Arc<str>> {
        self.measure
    }

    /// Which figure of its window's blocks each of its values is; `None` for what they make together.
    pub(crate) fn statistic(&self) -> Option<Statistic> {
        self.series.statistic
    }

    /// How many of `total` rows of `index` the next block leaves as they are: all, but for an unfinished one that is of
    /// all of its period's blocks. One read at the period's last block has a value to compare, though the next block can
    /// change it. So has one over a window, within a day alone: over a month, the hash rate is of all the month's blocks.
    pub(crate) fn whole_rows(&self, index: Index, total: usize, unfinished: Option<&UnfinishedRow>) -> usize {
        let is_whole = matches!(self.blocks(), Blocks::First | Blocks::Last)
            || (self.window().is_some() && is_within_a_day(index));
        total - usize::from(!is_whole && unfinished.is_some())
    }
}

impl ResolvedSeriesInfo<'_> {
    /// What each of its values is taken over; `None` for one that its rows' own blocks say.
    pub(crate) fn window(&self) -> Option<Window> {
        self.series.window()
    }

    /// What its values measure and, for a figure of several blocks, which one: `Transactions. Change over 30 days.`
    fn unit(&self) -> Option<String> {
        Some(self.series.unit(self.measure?))
    }

    /// Its unit and what a row of `index` holds: how a period's blocks make one, or that a block's is its own. One served by
    /// block alone has no period's rule to tell it by, and a block's median time is of eleven: its unit says all there is.
    pub(crate) fn row_unit(&self, index: Index) -> String {
        let rule = if index == Index::Height {
            self.series.period.map(|rule| {
                let is_its_own = self.window().is_none() && rule.blocks == Blocks::All;
                if is_its_own { "Each row: that block alone." } else { "Each row: the value at that block." }.to_owned()
            })
        } else {
            self.series.period.filter(|_| index.is_period()).map(|rule| rule.row_sentence())
        };
        let parts = [self.unit(), rule];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    pub fn into_info(self) -> SeriesInfo {
        SeriesInfo {
            description: self.series.description.clone(),
            indexes: self.series.indexes().collect(),
            nullable: self.series.nullable().collect(),
            value_type: self.value_type.into(),
            unit: self.unit().map(Arc::from),
            accumulation: self.series.accumulation,
            aliases: self.series.aliases.to_vec(),
        }
    }
}
