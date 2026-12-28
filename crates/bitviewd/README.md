# Bitview

Bitview is a free, open-source Bitcoin data server: on-chain metrics, blocks, mempool and mining data, with charts and an API, at [bitview.space](https://bitview.space) or beside your own Bitcoin Core node. Learn more at
[bitview.space/dev](https://bitview.space/dev/).

This package provides the `bitviewd` executable: the official plugin composition
(`bitview_default`) run by the `bitview` daemon runtime, which owns command-line
arguments, configuration files, logging, signal handling, and serving.

[bitview.space](https://bitview.space) is the official free hosted instance.

## Requirements

- macOS or Linux, with `bitviewd` run as the same user as Bitcoin Core: Core lets no other user
  read its files, [unless you open them](https://bitview.space/self-host/when-it-goes-wrong/)
- On Linux, a C compiler and Git (`sudo apt install build-essential git` on Debian or Ubuntu)
- Rust, from [rustup.rs](https://rustup.rs)
- Bitcoin Core on mainnet, testnet3, testnet4, public signet or regtest with
  `server=1` in `bitcoin.conf`. Bitview's mining templates are available on
  mainnet and regtest.
- Access to `blk*.dat` files, complete from genesis, always (no pruned
  node)
- About 260 GiB of free disk for the first sync, of which Bitview keeps about 200 (December 2026;
  [today's figure](https://bitview.space/self-host/)), plus Bitcoin Core storage and growth
  headroom (see [Disk usage](#disk-usage))
- 16 GB of RAM at least, for the build (nearly 13 GB on a 4-core Linux machine) as much as for a full
  sync (see [bitview.space/benchmarks](https://bitview.space/benchmarks/) for what each measured run used)

## Disk usage

Bitview storage uses [sparse files](https://en.wikipedia.org/wiki/Sparse_file).
Tools like `ls -l` or Finder report the logical file size (>1 TB), not actual
disk usage. Use `du -sh ~/.bitview` to see allocated space.

After the first sync, keep 65 GB free: some upgrades work a part of the data out again and need it for a few minutes
(December 2026; it grows with the chain). With less, Bitview says what is missing and waits until it is there.
With less than 5 GB free it reads no new block, as a full disk could leave wrong numbers behind. Waiting payments and
fee estimates stand still for that time too. On a Mac, go by `df -h`: Finder also counts room that macOS could clear.

## Install

<!-- install -->
```bash
rustup update && RUSTFLAGS="-C target-cpu=native" cargo install --locked bitviewd --tag v2026.12.6 --git https://github.com/bitvieworg/bitview
```
<!-- /install -->

This updates Rust, then builds the release the tag names with optimizations
tuned to your CPU. Leave `RUSTFLAGS` out for a portable build.

## Update

Run the install command as [bitview.space/self-host/](https://bitview.space/self-host/) gives it now.
Cargo replaces the existing executable. Indexed data is reused when its on-disk
format is unchanged; otherwise it is reset and resynced automatically on the next
run.

## Run

```bash
bitviewd
```

Bitview opens its address (`http://localhost:3110`, this machine only: set
`serverbind = "0.0.0.0"` to serve your network, behind access control, since it has
no authentication), indexes the blockchain, computes datasets, serves them there, and
waits for new blocks.

## Generating clients during development

From the workspace, `cargo dev` regenerates the clients and starts the daemon; see the
Regenerating section of [`bitview_bindgen`](../bitview_bindgen/README.md#regenerating) for
`cargo bindgen` and `cargo prod`.

## First sync

The initial sync processes the entire blockchain: about half an hour on a 16 GB
Mac mini (M4 or M6) with a fast SSD, longer on slower disks and CPUs. Every measured run, with its
memory, disk and CPU, is at [bitview.space/benchmarks](https://bitview.space/benchmarks/).
Until it's done, `localhost:3110` says what Bitview is doing and, in a sync that runs
without a stop, how far it is and how long it still takes; then it becomes the site. A
program asking meanwhile gets the API's 503 `state_updating` with the same sentence. So
it is at every start: what Bitview waits for (Bitcoin Core, its login, its files) is said
there, and it goes on by itself once that is there.

## Options

```bash
bitviewd -h       # Show all options
bitviewd -V       # Show version
```

Command-line options override `~/.bitview/config.toml` for that run only. Edit the
file directly to persist settings:

```toml
bitviewdir = "/path/to/data"
bitcoindir = "/path/to/.bitcoin"
```

All fields are optional. See `bitviewd -h` for the full list.

Bitcoin Core is looked for as set here and, where nothing is set, in its usual folder and at its
usual port. If it isn't there, or its blocks aren't, what isn't set is taken from Bitcoin Core's
own settings: the folder chosen in its Mac app, and `datadir`, `blocksdir`, `rpcport`,
`rpccookiefile`, `rpcuser` and `rpcpassword` in the `bitcoin.conf` of its folder (with `rpcconnect`
set they aren't read: that Bitcoin Core may be on another machine). What it was told on its command
line, set here too. (`blocksdir` here is the folder that holds the `blk*.dat` files: the `blocks`
folder inside Bitcoin Core's `-blocksdir`.)

Until Bitcoin Core is found, with its login and its files, and is synced or knows the blocks that follow
Bitview's last one, both files are read again every five seconds: a correction needs no restart, except
of `serverbind` and `serverport`. From then on it does.

## Several servers behind one URL

One server needs nothing here, and neither does a load balancer that keeps each client
on one server (sticky sessions).

Without that affinity (round robin, DNS, a CDN spreading requests over origins), give
each server its own reachable URL and set it:

```toml
publicurl = "https://a.example.com"
```

Each answer no cache keeps (the diffs of the forming block and of the mempool among them, and errors) then names
its server in a `bitview-origin` header. An answer a cache keeps (`immutable`) names none:
the copy would go on naming a server that has since left. The Bitview clients (and the pages
they serve) send what follows to the named server, so such diffs come from
the server that holds the client's copy. Users still configure only the shared URL.

Set `publicurl` to the server's own address, on every server behind the shared URL. A server
that fails to answer, or whose answer neither names it nor is one a cache keeps, is skipped
for ten minutes and the request goes through the shared URL again, so a wrong or unreachable
`publicurl` costs one retried request at most every ten minutes. Each server's own URL also
gets its own cache, if a CDN sits in front.

## Block audits: back up, restore, share

A block audit compares a mined block with the one this server expected from its mempool. It is
the only lasting record here that the chain can't rebuild: a server that was restarting when a
block arrived has no audit of it, and one that loses its data loses them all. So each server gives
its own as text, 100 blocks a file, about 100 KB. To save those of blocks 978,900 to 981,099:

```bash
curl -fO "https://a.example.com/api/server/audits/[978900-981000:100]"
```

`/api/server/audits` lists the heights a server has audits of. A file with none of its own answers
404, and curl goes on to the next.

A block has its line about seven hours after it was mined, and the line never changes. Each
names its `observer`, the server that saw the block: its `publicurl`, or `local` without one. Set
`publicurl` before sharing files: servers without one all count as the same server.

To restore a server, or fill its gaps from another's, put such files, as they are, in
`<bitviewdir>/mempool/audit-imports/`:

```bash
mkdir -p ~/.bitview/mempool/audit-imports # use your own bitviewdir
cd ~/.bitview/mempool/audit-imports
curl -f https://b.example.com/api/server/audits/981000 -o .b-981000 && mv .b-981000 b-981000
```

Any name works: `b-` keeps two servers' files apart, and the dot keeps a file from being read
before it is whole. Once it is idle, bitviewd takes one a second, removes it, and logs how
many audits it took, if it lacked any. Each block then shows who observed it. A server's own
audit always comes first: it is never replaced, and it replaces another server's. Lines that
can't be right (another chain's block, a transaction that isn't there, a file of another
format) are refused and logged, the rest taken, and the file is kept as `.<name>.refused`.
bitviewd can't check who wrote a file, and an audit once taken stays: use only files from
servers you trust.

With `--cdn`, purge the CDN's cache after an upgrade, an import, or a change of `publicurl`,
`siteurl`, `maxweight` or `maxutxos`: what it already keeps doesn't show corrected numbers, new
audits or names, and its copy of `/openapi.json` goes on giving the old address and limits.

## Environment variables

```bash
LOG=debug bitviewd    # Enable debug logging while retaining noise filters
RUST_LOG=... bitviewd # Control log filtering directly
```

## Files

```text
~/.bitview/config.toml   Daemon configuration, always read from here

<bitviewdir>/
├── files/       Files of your own to serve, if you make it
├── logs/        Runtime logs
├── mempool/     Block audits and the RBF graveyard
└── plugins/     One directory per active plugin ID
```

`<bitviewdir>` is `~/.bitview` by default, with a chain subfolder (for
example `testnet4/`) on any network but mainnet, and can be changed with
`--bitviewdir`; `config.toml` does not move with it.

A file you put in `files/` is served to everyone who reaches the server, at `/api/files/<its name>`, and read again at
each request: names of small letters, digits, `-`, `_` and `.`, up to 8 MiB, no folders or links. To replace one, write
the new one beside it under a name with a leading dot, which isn't served, then rename it: written over in place, it can
be sent half done.

The active composition owns the entire `plugins/` directory. At startup,
Bitview removes every entry whose name is not claimed by an active plugin ID.
Use a different `bitviewdir` when omitted plugin data must be preserved.

Plugin compatibility is defined by
[`bitview_plugin`](https://crates.io/crates/bitview_plugin). The platform and
plugin APIs are experimental.

## Custom plugins

The [custom plugin example](https://github.com/bitvieworg/bitview/tree/main/examples/custom_plugin)
is a complete, runnable template: a program that calls
[`bitview::run`](https://crates.io/crates/bitview) with the default plugins and one more. See the
`bitview` README for other compositions and features.

## License

MIT
