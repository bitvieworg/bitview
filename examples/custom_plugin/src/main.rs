use bitview::{Result, run};
use bitview_custom_plugin_example::composition::Plugins;

#[global_allocator]
static GLOBAL: bitview_alloc::MiMalloc = bitview_alloc::MiMalloc;

fn main() -> Result<()> {
    bitview_default::build_thread_pool();
    run(Plugins::import)
}
