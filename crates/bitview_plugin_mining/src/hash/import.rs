use bitview_plugin_blocks::DifficultyVecs;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_vecs::{PerBlock, PercentPerBlock};
use bitview_error::Result;
use bitview_primitives::Version;
use vecdb::Database;

use super::{
    Vecs,
    vecs::{HashPriceValueVecs, HashRateSmaVecs, NetworkRate, RateVecs},
};

impl Vecs {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        mappings: &MappingsVecs,
        difficulty: &DifficultyVecs,
    ) -> Result<Self> {
        let v1 = Version::new(1);
        let v2 = Version::TWO;
        let v7 = Version::new(7);
        let v9 = Version::new(9);
        let v10 = Version::new(10);

        Ok(Vecs {
            hashrate: RateVecs {
                value: NetworkRate::import(db, "hashrate", version + v7, mappings, difficulty)?,
                sma: HashRateSmaVecs {
                    _1w: PerBlock::import(db, "hashrate_sma_1w", version + v1, mappings)?,
                    _1m: PerBlock::import(db, "hashrate_sma_1m", version + v1, mappings)?,
                    _2m: PerBlock::import(db, "hashrate_sma_2m", version + v1, mappings)?,
                    _1y: PerBlock::import(db, "hashrate_sma_1y", version + v1, mappings)?,
                },
                ath: PerBlock::import(db, "hashrate_ath", version + v2, mappings)?,
                drawdown: PercentPerBlock::import(db, "hashrate_drawdown", version + v2, mappings)?,
            },
            hash_price: HashPriceValueVecs {
                value: PerBlock::import(db, "hash_price", version + v10, mappings)?,
                atl: PerBlock::import(db, "hash_price_atl", version + v10, mappings)?,
                rebound: PercentPerBlock::import(db, "hash_price_rebound", version + v10, mappings)?,
            },
            hash_value: HashPriceValueVecs {
                value: PerBlock::import(db, "hash_value", version + v9, mappings)?,
                atl: PerBlock::import(db, "hash_value_atl", version + v9, mappings)?,
                rebound: PercentPerBlock::import(db, "hash_value_rebound", version + v9, mappings)?,
            },
        })
    }
}
