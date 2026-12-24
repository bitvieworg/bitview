use bitview_primitives::FeeRate;

/// A fee level: a rate's first two digits, from 0.010 sat/vB up; 0 is everything under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Level(pub u16);

/// Two more edges, in milli-sat/vB: with them each of the 39 levels mempool.space keeps is a sum of
/// ours.
const EXTRA: [u64; 2] = [125_000, 175_000];

impl Level {
    pub fn of(rate: FeeRate) -> Self {
        let milli = rate.or_zero().milli();
        if milli < 10 {
            return Self(0);
        }
        let zeros = milli.ilog10() - 1;
        let digits = zeros * 90 + (milli / 10u64.pow(zeros)) as u32 - 9;
        Self(digits as u16 + EXTRA.iter().filter(|&&edge| milli >= edge).count() as u16)
    }
}
