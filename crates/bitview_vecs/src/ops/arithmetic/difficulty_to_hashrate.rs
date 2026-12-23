use bitview_primitives::{Difficulty, HASHES_PER_DIFFICULTY, Hashrate, TARGET_BLOCK_SECONDS};
use vecdb::UnaryTransform;

pub struct DifficultyToHashrate;

impl UnaryTransform<Difficulty, Hashrate> for DifficultyToHashrate {
    #[inline(always)]
    fn apply(difficulty: Difficulty) -> Hashrate {
        const PER_SECOND: f64 = HASHES_PER_DIFFICULTY / TARGET_BLOCK_SECONDS as f64;
        Hashrate::from(*difficulty * PER_SECOND)
    }
}
