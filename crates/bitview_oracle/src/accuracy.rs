/// The first year the oracle priced a block.
const FIRST_YEAR: u16 = 2015;
/// The last block measured.
pub const MEASURED_TO: usize = 974_802;
/// Each year since [`FIRST_YEAR`], in percent: the README's accuracy "By year", its Median and Max columns.
/// Measured again, all change.
const YEARS: [(f32, f32); 12] = [
    (0.26, 33.8),
    (0.33, 16.9),
    (0.45, 28.6),
    (0.18, 28.8),
    (0.16, 17.2),
    (0.10, 11.6),
    (0.07, 14.4),
    (0.07, 6.8),
    (0.10, 6.6),
    (0.10, 6.7),
    (0.11, 5.5),
    (0.11, 3.5),
];

/// How far a year's prices were from exchanges' high-low range at the same block, in percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YearError {
    pub year: u16,
    /// Half its blocks were this near, or nearer.
    pub median: f32,
    pub worst: f32,
}

/// The errors of the years `from` to `to`; of the first or the last one measured, where they are outside those.
pub fn year_errors(from: u16, to: u16) -> impl DoubleEndedIterator<Item = YearError> {
    let row = |year: u16| usize::from(year.saturating_sub(FIRST_YEAR)).min(YEARS.len() - 1);
    (row(from)..=row(to)).map(|row| {
        let (median, worst) = YEARS[row];
        YearError { year: FIRST_YEAR + row as u16, median, worst }
    })
}
