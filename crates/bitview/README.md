# Bitview runtime

`bitview` is the daemon runtime for a statically typed Bitview plugin set. It
reads the configuration file and arguments, initializes logging and the shutdown
handler, and owns bootstrap, updates, mempool tracking, queries, and HTTP
serving. It never selects a composition: the official one lives in
`bitview_default` and the official binary is
[`bitviewd`](https://crates.io/crates/bitviewd).

- `bitview::run(import)` is the whole daemon for a composition's import
  function: what `bitviewd` and custom binaries call from `main`.
- `bitview::Config` is the file/argument configuration (`~/.bitview/config.toml`);
  `Config::connect()` looks for the node once and resolves it into a `RunConfig`, or says what
  is missing.

## Lifecycle

The server's address opens before anything that can take long or fail. Until the site is
there it answers with the last message logged to the target `bitview_logger::NOW`, which says
what the start waits for or does: a page to a browser, the API's 503 `state_updating` to a
program. The same listener then serves the site. A node, a login or block files that aren't
there are looked for again every five seconds, by settings read anew each time. What ends the
run: settings that can't be read when it starts, a taken port, or data another process holds.

`bitview::bootstrap` imports the composition (each import under the shutdown
lock), creates each active plugin's root, rejects duplicate plugin IDs, and fully
computes it before anything is served; a composition may request drop/reimport
cycles (`BootstrapAction::Reimport`) to release transient startup memory, and such
a partial pass commits with `complete = false`. Each later update computes the
complete composition, then commits its pipeline-wide publication cursor
(`ComputePluginSet::commit`), which is what readers see. One whose index neither
rolled back nor appended a block (no new block, or one the reader can't read)
computes and commits nothing: the last publication stands, and the runner tries
again after its one-second idle wait.

Plugin-root cleanup is intentionally destructive. The active composition owns
the complete `<data>/plugins` directory, and bootstrap removes every entry not
claimed by an active `PluginId`. Compositions whose stored data must coexist
should use separate data roots.

The runner is designed for one long-lived instance per process. Its query view
and process-wide services intentionally live until process exit; it is not a
start-stop or multi-instance application server.

## Custom compositions

The [custom plugin example](https://github.com/bitvieworg/bitview/tree/main/examples/custom_plugin)
is a complete, runnable template. It adds one plugin to the default ones with `bitview::Extended`,
which needs only what the plugin reads (`bitview::Extends`). Any other composition derives
`PluginSet` and `Traversable` and implements `ComputePluginSet` itself, as `bitview_default` does. A
custom binary depends on `bitview` plus the composition it runs:

```bash
cargo add bitview
```

`bitview` serves the generic series API with any composition: date and timestamp ranges need the
mappings plugin, and the rest needs only the indexer. `--features full-api` adds every other
endpoint (chain, mempool, oracle, URPD) and requires the plugins they read; the feature flows
through `bitview_server` to `bitview_query`, so their plugin crates are compiled only with it. The
indexer is the mandatory runner baseline. (`series` still exists and does nothing.)

## License

MIT
