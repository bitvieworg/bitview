# Run Bitview with Docker

This builds Bitview from its source code and runs it beside a Bitcoin Core node you already have.

On a Mac, [Bitview without Docker](https://bitview.space/self-host/) is two commands and much
faster: it reads the whole blockchain in about half an hour on a recent Mac
([measured runs](https://bitview.space/benchmarks/)), where Docker takes several hours.

## Requirements

- Docker, with Buildx and Docker Compose v2 or later. On a Mac or Windows, [Docker
  Desktop](https://docs.docker.com/desktop/) has them all. On Linux, install [Docker
  Engine](https://docs.docker.com/engine/install/), then
  [let your user run it](https://docs.docker.com/engine/install/linux-postinstall/)
- Bitcoin Core, fully synced, not pruned, with `server=1` in `bitcoin.conf`, a file in its data
  directory. Restart Bitcoin Core after adding it
- A readable Bitcoin Core data directory containing `blocks/`
- On Linux, Bitcoin Core running as the user with ID 1000, usually the first account
  made on the machine (`id -u` prints yours). The container reads Bitcoin Core's files
  as that user, and Core lets no other user read them
- About 260 GiB for the first sync, of which Bitview keeps about 200 (December 2026;
  [today's figure](https://bitview.space/self-host/)), plus Bitcoin Core storage and growth
  headroom. Keep 65 GB free after that: some upgrades need it for a few minutes. With less, the
  upgrade says what is missing and waits
- 16 GB of RAM at least, for the build as much as for a full sync

## Give Docker enough room

On a Mac and on Windows, Docker runs inside a virtual machine: a small computer within yours, with a
memory and a disk of its own. Give it 12 GB of memory, all the processor cores and a disk of 400 GB.

That disk is one file on your computer's own drive, and grows as it is used. The drive needs 300 GB
free, or the file goes on another one.

- **Docker Desktop:** Settings, then Resources. Set "Memory limit" to 12 GB, "CPU limit" to its
  highest and "Disk usage limit" to 400 GB. "Disk image location" puts the file on another drive. On
  Windows with WSL 2, the memory is set in a file named
  [`.wslconfig`](https://learn.microsoft.com/windows/wsl/wsl-config) instead.
- **Colima**, which has 2 GB of memory and a disk of 100 GB unless told otherwise:

  ```bash
  colima start --cpu 8 --memory 12 --disk 400 --mount /path/to/bitcoin
  ```

  `--mount` is Bitcoin Core's data directory: Colima sees only your home folder unless told. To put
  the file on another drive, enter `export COLIMA_HOME=/Volumes/SSD/colima` first, there and
  in every new terminal. If Colima already runs, enter `colima stop` before all this.

Then see what Docker has. On Linux too, where this shows the computer's own disk:

```bash
docker run --rm busybox sh -c 'df -h / && free -h'
```

In the first table, "Available" should say 300 GB or more. In the second, "total" on the "Mem" line
should say about 12 GB or more. With less, the build or the first sync stops halfway.

## Start

Get the code, then copy the example settings:

```bash
git clone https://github.com/bitvieworg/bitview
cd bitview
cp docker/.env.example docker/.env
```

Before you start the container, set two values in `docker/.env`:

- `BITCOIN_DATA_DIR`: Bitcoin Core's data directory on this machine, as a full path.
- `BTC_RPC_HOST`: Bitcoin Core's address as the container sees it. The example's
  `localhost` means the container itself, where there is no Bitcoin Core:
  [Reach Bitcoin Core](#reach-bitcoin-core) says what to put instead.

Then build the image and start it, from the `bitview` directory:

```bash
docker compose -f docker/docker-compose.yml up -d --build
```

This builds Bitview, in under ten minutes on a recent Mac, and starts it. The first start
then reads the whole blockchain, for several hours in Docker on a Mac: keep it awake. Until it is
done, <http://localhost:7070> says what Bitview is doing and, in a sync that runs without a stop,
how far it is and how long it still takes. To follow its log (Ctrl+C leaves the log, and Bitview
goes on):

```bash
docker compose -f docker/docker-compose.yml logs -f
```

The log says `Waiting for new blocks...` once it is ready. Bitview is on port 7070,
on this machine only (port 3110 inside the container):

- Website: <http://localhost:7070>
- Interactive API: <http://localhost:7070/api>
- Health: <http://localhost:7070/health>

Inside the container Bitview listens on all interfaces: the image passes
`--serverbind 0.0.0.0`, which overrides any `serverbind` in its `config.toml`.
Who can reach it is set by the port mapping; to open it to other machines, map
`7070:3110` instead.

## Configuration

The Compose file passes settings to `bitviewd` as command-line arguments.
These environment variables are interpolated when Compose starts:

| Variable | Purpose | Default |
|---|---|---|
| `BITCOIN_DATA_DIR` | Host path to the Bitcoin Core data directory | `/path/to/bitcoin` |
| `BTC_RPC_HOST` | Bitcoin Core RPC host as reached from the container | `localhost` |
| `BITVIEW_DATA_VOLUME` | Docker volume used for Bitview data | `bitview_bitview-data` |

Edit the `command:` section in [`docker-compose.yml`](./docker-compose.yml) for
other `bitviewd` options.

### Reach Bitcoin Core

- Bitcoin Core on the same machine, macOS or Windows: set
  `BTC_RPC_HOST=host.docker.internal`.
- Bitcoin Core on the same machine, Linux: [see below](#bitcoin-core-on-the-same-linux-machine).
- Bitcoin Core in another container: use its service name on a shared Docker
  network.
- Remote Bitcoin Core: use its reachable hostname or IP address.

Bitview authenticates with Bitcoin Core's cookie by default, and there is
nothing to set: it reads `.cookie` in `BITCOIN_DATA_DIR`. For a username and
password instead, write `user:password` to `docker/rpc-credentials` (the
cookie's format, readable by UID 1000; git ignores it) and uncomment the
`secrets` lines and the `--rpccookiefile` lines in `docker-compose.yml`: the
credentials reach the container as a mounted secret, never on its command line,
where `ps` would show them.

#### Bitcoin Core on the same Linux machine

By default Bitcoin Core answers only programs on the machine itself, and a
container counts as another computer. Let it also listen on Docker's bridge, the
private network between the machine and its containers. Add to `bitcoin.conf`,
then restart Bitcoin Core:

```ini
rpcbind=127.0.0.1
rpcbind=172.17.0.1
rpcallowip=172.16.0.0/12
```

and set this in `docker/.env`:

```bash
BTC_RPC_HOST=172.17.0.1
```

`172.17.0.1` is the machine's address on that bridge unless you changed Docker's
settings; `ip -4 addr show docker0` prints it. Never write `rpcbind=0.0.0.0`
instead: that opens Bitcoin Core's RPC to every network the machine is on. The
address exists only once Docker has started, so if Bitcoin Core started first,
restart it. This can happen at every reboot: if systemd starts Bitcoin Core, add
`After=docker.service` to the `[Unit]` section of its service file. If a
firewall such as `ufw` is on, let the containers through:
`sudo ufw allow from 172.16.0.0/12 to 172.17.0.1 port 8332 proto tcp`.

## Data storage

The default named volume is `bitview_bitview-data`, the one Compose has always
made for this project. To select another named volume, set `BITVIEW_DATA_VOLUME`.

For a bind mount:

1. Set `BITVIEW_DATA_DIR` in `docker/.env`.
2. Uncomment the bind-mount line and comment the named-volume line in
   [`docker-compose.yml`](./docker-compose.yml).
3. Remove the top-level `volumes:` declaration if it is no longer used.

Bitview uses sparse files. Docker volume inspection may report logical sizes
above 1 TiB; use `du -sh` on the volume mount point to see allocated space.

## Update

```bash
git pull --autostash
docker compose -f docker/docker-compose.yml up -d --build
```

Run them from the `bitview` directory. The first line gets the latest code, the same
that bitview.space runs, often newer than the last numbered release. It keeps your
edits to `docker-compose.yml` and never touches `docker/.env`. The second builds it
and restarts the container. Your data stays in its volume.
[Changes](https://bitview.space/changes/) says what changed and whether anything is
computed again.

## Operate

```bash
docker compose -f docker/docker-compose.yml ps
docker compose -f docker/docker-compose.yml logs -f
docker compose -f docker/docker-compose.yml stop
```

A stop waits for the write in progress: under a second once synced, minutes
during the first sync. Compose gives it 30 minutes (`stop_grace_period`) before
it kills the process, which would cut that write.

The Bitcoin directory is mounted read-only and `bitviewd` runs as the non-root
`bitview` user (UID 1000). If startup reports a permission error on Linux, check which
user runs Bitcoin Core ([Requirements](#requirements)).
