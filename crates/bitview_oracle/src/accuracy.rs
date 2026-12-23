use crate::START_HEIGHT_SLOW;

/// The first year the oracle priced a block.
const FIRST_YEAR: u16 = 2015;
/// The last block measured.
pub const MEASURED_TO: usize = 974_802;
/// The worst block of each year since [`FIRST_YEAR`], in percent: the README's accuracy "By year", its Max column.
/// Measured again, all change.
const WORST: [f32; 12] = [33.8, 16.9, 28.6, 28.8, 17.2, 11.6, 14.4, 6.8, 6.6, 6.7, 5.5, 3.5];

/// The price's worst block of a year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorstError {
    pub year: u16,
    /// How far its price was from exchanges' high-low range, in percent.
    pub percent: f32,
}

/// How far from exchanges' the prices were that a figure of block `height`, in `year`, can rest on: the worst of all
/// years up to it, since what holders paid is made of old prices too, then its own year's, or the last measured one's.
/// `None` below [`START_HEIGHT_SLOW`], where the prices are exchanges' own.
pub fn worst_errors(height: usize, year: u16) -> Option<[WorstError; 2]> {
    if height < START_HEIGHT_SLOW {
        return None;
    }
    let last = usize::from(year.saturating_sub(FIRST_YEAR)).min(WORST.len() - 1);
    let of = |row: usize| WorstError { year: FIRST_YEAR + row as u16, percent: WORST[row] };
    let worst = (0..=last).map(of).max_by(|a, b| a.percent.total_cmp(&b.percent))?;
    Some([worst, of(last)])
}
