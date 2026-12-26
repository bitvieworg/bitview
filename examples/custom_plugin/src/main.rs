//! Bitview's default plugins and one more.

mod near_full_blocks;

use bitview::{Extended, Result, run};
use bitview_default::DefaultPlugins;

use near_full_blocks::NearFullBlocks;

#[global_allocator]
static GLOBAL: bitview_alloc::MiMalloc = bitview_alloc::MiMalloc;

fn main() -> Result<()> {
    bitview_alloc::tune();
    bitview_default::build_thread_pool();
    run(|context, reader| {
        Ok(Extended {
            base: DefaultPlugins::import(context, reader)?,
            plugin: NearFullBlocks::import(context)?,
        })
    })
}
