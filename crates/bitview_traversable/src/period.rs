use bitview_primitives::Accumulation;

/// How a series' blocks make a day, a month or any other period: a type that publishes period
/// values takes one of these words, and none is assumed. The word is what computes the period's
/// value or names what does, so the value, the sentence its description ends with and its
/// [`Accumulation`] come from one choice. A series by block alone takes none: it publishes no
/// period value.
pub trait PeriodWord: Clone + Copy + Send + Sync + 'static {
    const RULE: PeriodRule;
}

/// What a [`PeriodWord`] says of its series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeriodRule {
    pub accumulation: Accumulation,
    pub blocks: Blocks,
    /// Ends the description of every series the word is given to.
    pub sentence: &'static str,
}

impl PeriodRule {
    /// Its sentence, beside rows that are periods: `Each row: the total over the period.`
    pub fn row_sentence(&self) -> String {
        self.sentence.replacen("At time-period indexes, ", "Each row: ", 1)
    }
}

/// Which of its blocks a period's value is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocks {
    First,
    Last,
    Highest,
    Lowest,
    /// All of them together: their sum, their median, their rate.
    All,
}

/// A word whose value for a period is the one at the period's last block.
pub trait AtLastBlock: PeriodWord {}

macro_rules! words {
    ($($(#[$doc:meta])* $word:ident: $accumulation:ident, $blocks:ident, $sentence:literal;)+) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Copy, Debug)]
            pub struct $word;

            impl PeriodWord for $word {
                const RULE: PeriodRule = PeriodRule {
                    accumulation: Accumulation::$accumulation,
                    blocks: Blocks::$blocks,
                    sentence: $sentence,
                };
            }
        )+
    };
}

words! {
    /// Amounts that add up: a period is the sum of its blocks.
    Total: Flow, All, "At time-period indexes, the total over the period.";
    /// Something that holds at each block (a price, a supply, a ratio, a trailing window): a period
    /// is its last block. Never a figure of one block's own contents: the last block's median isn't
    /// the day's.
    State: Level, Last, "At time-period indexes, the value at the last block at or before the period's end.";
    /// A running total since the start of the chain: a state whose differences are amounts.
    RunningTotal: Cumulative, Last, "At time-period indexes, the value at the last block at or before the period's end.";
    /// A period is the highest of its blocks.
    Highest: Level, Highest, "At time-period indexes, the highest of the period's blocks.";
    /// A period is the lowest of its blocks.
    Lowest: Level, Lowest, "At time-period indexes, the lowest of the period's blocks.";
    /// Where a period begins: its opening price, its date, its first block.
    Start: Level, First, "At time-period indexes, the value at the period's start.";
    /// What the blocks' values don't give (a median, different addresses): each period is worked out
    /// over everything in it, and only the periods worked out are published.
    Whole: Level, All, "At time-period indexes, worked out over the whole period.";
}

impl AtLastBlock for State {}
impl AtLastBlock for RunningTotal {}
