use bitview::{Extends, ImportContext, UpdateContext};
use bitview_default::DefaultPlugins;
use bitview_error::Result;
use bitview_plugin::{ComputePlugin, Plugin, PluginId, PluginStorage, compute_items};
use bitview_plugin_indexer::HasIndexer;
use bitview_primitives::{Count, Height, Version, Weight32};
use bitview_traversable::Traversable;
use vecdb::{
    ComputeVec, Database, ImportableVec, PcoVec, ReadableVec, Rw, StorageMode, VecIndex,
};

/// Names the plugin's folder and its place in the catalog. Raise the version whenever the rule
/// below changes: rows already stored are kept otherwise.
const STORAGE: PluginStorage = PluginStorage::new(PluginId::new("near_full_blocks"), Version::ONE);

/// 90% of the heaviest block Bitcoin allows.
const NEAR_FULL_WEIGHT: u32 = 3_600_000;

#[derive(Traversable, Plugin)]
#[plugin(storage = STORAGE)]
pub struct NearFullBlocks<M: StorageMode = Rw> {
    #[traversable(skip)]
    db: Database,

    /// Blocks in a row, up to this one, that are at least 90% full: 0 at a block that isn't.
    #[traversable(unit = "blocks")]
    streak: M::Stored<PcoVec<Height, Count>>,
}

impl NearFullBlocks {
    pub fn import(context: ImportContext<'_>) -> Result<Self> {
        STORAGE.import_with_recovery(context, || {
            let db = STORAGE.open_database(context, 1)?;
            let streak = PcoVec::import(&db, "near_full_block_streak", STORAGE.schema_version())?;
            STORAGE.finalize_database(&db)?;
            Ok(Self { db, streak })
        })
    }
}

pub struct Dependencies<'a> {
    /// The first height that may have changed since the last update, a reorg's included.
    from: Height,
    block_weights: &'a PcoVec<Height, Weight32>,
}

impl Extends<DefaultPlugins> for NearFullBlocks {
    fn dependencies(defaults: &DefaultPlugins) -> Dependencies<'_> {
        let indexer = defaults.indexer();
        Dependencies {
            from: indexer.compute_start().height,
            block_weights: &indexer.vecs().blocks.weight,
        }
    }
}

impl ComputePlugin for NearFullBlocks {
    compute_items!(Dependencies, db);

    fn compute_state(
        &mut self,
        Dependencies { from, block_weights }: Dependencies<'_>,
        context: UpdateContext<'_>,
    ) -> Result<()> {
        // The row before: read from disk for the first one computed, then carried.
        let mut previous = None;

        self.streak.compute_transform(
            from,
            block_weights,
            |(height, weight, stored)| {
                let before = previous.unwrap_or_else(|| {
                    height.to_usize().checked_sub(1).map_or(Count::ZERO, |index| {
                        stored.collect_one_at(index).expect("the row before is stored")
                    })
                });
                let streak = if u32::from(weight) >= NEAR_FULL_WEIGHT {
                    before + Count::new(1)
                } else {
                    Count::ZERO
                };
                previous = Some(streak);
                streak
            },
            context.exit(),
        )?;
        Ok(())
    }
}
