use std::sync::Arc;

use bitview_api::SeriesInfo;
#[cfg(feature = "full-api")]
use bitview_primitives::Accumulation;
use bitview_primitives::{Index, SeriesName};
#[cfg(feature = "full-api")]
use bitview_traversable::{Blocks, Statistic, Window};

use super::{SeriesRegistry, series::Series};

/// Borrowed metadata resolution; materialize the response only when needed.
pub struct ResolvedSeriesInfo<'a> {
    series: &'a Series<'a>,
    value_type: &'static str,
    unit: Option<&'a Arc<str>>,
}

impl SeriesRegistry<'_> {
    pub(crate) fn resolve_series_info(
        &self,
        series: &SeriesName,
    ) -> Option<ResolvedSeriesInfo<'_>> {
        let series = self.series(series.as_str())?;
        let value_type = series.first()?.vec.value_type_name();
        let unit = series.unit.as_ref().or_else(|| self.units.get(value_type));
        Some(ResolvedSeriesInfo {
            series,
            value_type,
            unit,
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

    /// What each of its values is taken over; `None` for one that [`Self::blocks`] alone says.
    pub(crate) fn window(&self) -> Option<Window> {
        let is_total = self.series.accumulation == Accumulation::Cumulative;
        self.series.window.or(is_total.then_some(Window::Chain))
    }

    /// Which figure of its window's blocks each of its values is; `None` for what they make together.
    pub(crate) fn statistic(&self) -> Option<Statistic> {
        self.series.statistic
    }
}

impl ResolvedSeriesInfo<'_> {
    /// What its values measure and, in a row of a period, how the period's blocks make one.
    pub(crate) fn row_unit(&self, index: Index) -> String {
        let rule = self.series.period.filter(|_| index.is_period()).map(|rule| rule.row_sentence());
        let parts = [self.unit.map(ToString::to_string), rule];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    pub fn into_info(self) -> SeriesInfo {
        SeriesInfo {
            description: self.series.description.clone(),
            indexes: self.series.indexes().collect(),
            nullable: self.series.nullable().collect(),
            value_type: self.value_type.into(),
            unit: self.unit.cloned(),
            accumulation: self.series.accumulation,
            aliases: self.series.aliases.to_vec(),
        }
    }
}
