use crate::START_HEIGHT_SLOW;

/// The first year the oracle priced a block.
const FIRST_YEAR: u16 = 2015;
/// The last block measured.
pub const MEASURED_TO: usize = 974_802;
/// The worst block of each year since [`FIRST_YEAR`], in percent: the README's accuracy "By year", its Max column.
/// Measured again, all change.
const WORST: [f32; 12] = [33.8, 16.9, 28.6, 28.8, 17.2, 11.6, 14.4, 6.8, 6.6, 6.7, 5.5, 3.5];

/// How far a price can be from exchanges'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorstError {
    /// The year it was measured over.
    pub year: u16,
    /// How far the price was from exchanges' high-low range at that year's worst block.
    pub percent: f32,
}

/// How far the price of block `height`, of `year`, can be from exchanges': its year's worst error, or the last
/// year's measured for a later one. `None` below [`START_HEIGHT_SLOW`], where the prices are exchanges' own.
pub fn worst_error(height: usize, year: u16) -> Option<WorstError> {
    if height < START_HEIGHT_SLOW {
        return None;
    }
    let row = usize::from(year.saturating_sub(FIRST_YEAR)).min(WORST.len() - 1);
    Some(WorstError { year: FIRST_YEAR + row as u16, percent: WORST[row] })
}
