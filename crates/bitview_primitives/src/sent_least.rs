use crate::Sats;

/// What a payment sent at least, and whether one address got it all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentLeast {
    pub sats: Sats,
    /// One address gets all that doesn't go back, and at most a hundredth goes back.
    pub all_to_one_address: bool,
}

impl SentLeast {
    /// The one rule for it. `others` is what goes to each script the payment doesn't spend from, in any order, a script as
    /// often as it is paid; `returned` what goes back to those it does. An `OP_RETURN` amount is in neither: nobody gets it.
    ///
    /// All that others get counts. But where at most a hundredth of it all goes back and two or more others get something,
    /// the largest share doesn't: it may be change sent to a new address, as so small a part is unlikely to be the change.
    pub fn new<Script: Ord>(others: &mut [(Script, Sats)], returned: Sats) -> Self {
        others.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
        let (mut receivers, mut sent, mut largest) = (0, Sats::ZERO, Sats::ZERO);
        for outputs in others.chunk_by(|(a, _), (b, _)| a == b) {
            let share: Sats = outputs.iter().map(|&(_, value)| value).sum();
            receivers += usize::from(!share.is_zero());
            sent += share;
            largest = largest.max(share);
        }
        let little_back = u64::from(returned) * 100 <= u64::from(sent + returned);
        Self {
            sats: if little_back && receivers > 1 { sent - largest } else { sent },
            all_to_one_address: little_back && receivers == 1,
        }
    }
}
