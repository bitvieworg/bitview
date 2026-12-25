use benchmark::Benchmark;
use bitview::{Config, ImportContext, Progress, RunConfig, UpdateContext, raise_fd_limit};
use bitview_default::DefaultPlugins;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_logger::{LevelFilter, init_with_default_level};
use std::process::ExitCode;
use tracing::{info, warn};
use vecdb::Budgeted;

mod benchmark;

#[global_allocator]
static GLOBAL: bitview_alloc::MiMalloc = bitview_alloc::MiMalloc;

fn main() -> ExitCode {
    bitview_alloc::tune();
    bitview_default::build_thread_pool();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let (config, [skip_serial_recompute]) = Config::import_with([(
        "skip-serial-recompute",
        "End after the timed sync, without the serial recompute",
    )])?;
    // The indexer's line every 100 blocks, which `progress.csv` keeps.
    init_with_default_level(config.logs_path()?.as_deref(), LevelFilter::DEBUG)?;
    if let Err(error) = raise_fd_limit() {
        warn!("Can't raise the open-file limit: {error}");
    }
    let RunConfig { reader, server, cache_budget } = config.connect()?;
    Budgeted::init_global(cache_budget)?;
    let data_path = server.data_path;
    let client = reader.client();
    client.insist();
    client.wait_for_synced_node()?;

    let chain_height = client.get_last_height()?;
    let benchmark = Benchmark::new(
        &data_path,
        reader.blocks_dir(),
        chain_height,
        cache_budget,
    )?;
    info!("Benchmark results: {}", benchmark.path().display());
    let exit = Exit::new();
    exit.install_signal_handlers();

    let cleanup = benchmark.clone();
    exit.register_cleanup(move || {
        if let Err(error) = cleanup.abort() {
            eprintln!("Failed to close the interrupted benchmark {}: {error}", cleanup.path().display());
        }
    });

    benchmark.measure(
        ImportContext::new(&data_path, &exit),
        UpdateContext::new(&exit, &Progress::default()),
        !skip_serial_recompute,
        |context| DefaultPlugins::import(context, &reader),
    )?;
    info!("Benchmark saved to {}", benchmark.path().display());
    Ok(())
}
