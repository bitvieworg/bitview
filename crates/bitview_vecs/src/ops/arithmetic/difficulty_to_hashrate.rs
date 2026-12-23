use bitview_primitives::{Difficulty, Hashrate, TARGET_BLOCK_SECONDS};
use vecdb::UnaryTransform;

pub struct DifficultyToHashrate;

impl UnaryTransform<Difficulty, Hashrate> for DifficultyToHashrate {
    #[inline(always)]
    fn apply(difficulty: Difficulty) -> Hashrate {
        const MULTIPLIER: f64 = 4_294_967_296.0 / TARGET_BLOCK_SECONDS as f64;
        Hashrate::from(*difficulty * MULTIPLIER)
    }
}
