#!/usr/bin/env bash
# Refreshes the mining pool list and the website's pool logos from mempool.
set -euo pipefail

cd "$(dirname "$0")"

# Logos are named like the website's pool slug: the name's lowercase letters and digits. The pages draw only the logos
# assets/pools/logos.js lists, written here from the folder (a logo added by hand too: run again).
# A logo the folder holds is kept, since some are redrawn here: delete one to fetch it again.
python3 - <<'PY'
import json, os, re, textwrap, urllib.request

ASSETS = "../../website/assets/pools"
BASE = "https://mempool.space/resources/mining-pools"
LIST = "https://raw.githubusercontent.com/mempool/mining-pools/refs/heads/master/pools-v2.json"

# mempool's list as it is, with the former names ours holds. A name's `last_height` is the last block the pool signed as that;
# where its blocks' text didn't change with its name, the last before the day it `announced` the new one.
with urllib.request.urlopen(LIST, timeout=20) as response:
    pools = response.read().decode()
fetched = {pool["id"]: pool["name"] for pool in json.loads(pools)}
for pool in json.load(open("pools-v2.json")):
    former, today = pool.get("former_names", []), fetched.get(pool["id"], pool["name"])
    assert today == pool["name"] or pool["name"] in [name["name"] for name in former], (
        f"{pool['name']} is {today} in mempool's list: add {pool['name']} to its former_names, with its last block, and run again")
    if former:
        assert [name["last_height"] for name in former] == sorted(name["last_height"] for name in former), f"{pool['name']}: its former names go oldest first"
        names = ", ".join(json.dumps(name, ensure_ascii=False).replace("{", "{ ").replace("}", " }") for name in former)
        pools, found = re.subn(rf'("id": {pool["id"]},\n    "name": .*\n)', lambda line: f'{line[1]}    "former_names": [{names}],\n', pools)
        assert found == 1, f"{pool['name']}: not found by its id, its former names would be lost"
open("pools-v2.json", "w").write(pools)

def fetch(name):
    try:
        with urllib.request.urlopen(f"{BASE}/{name}", timeout=20) as response:
            if response.headers.get("Content-Type", "").startswith("image/svg"):
                return response.read()
    except Exception:
        pass
    return None

default = fetch("default.svg")
saved = 0
for pool in json.load(open("pools-v2.json")):
    slug = re.sub(r"[^a-z0-9]", "", pool["name"].lower())
    if os.path.exists(f"{ASSETS}/{slug}.svg"):
        continue
    logo = fetch(f"{slug}.svg")
    if logo and logo != default:
        open(f"{ASSETS}/{slug}.svg", "wb").write(logo)
        saved += 1
print(f"{saved} new pool logos")

# Each list a line of slugs filled to the width before the next.
files = sorted(name for name in os.listdir(ASSETS) if name.endswith(".svg"))
lists = {
    "LOGOS": [name[: -len(".svg")] for name in files if not name.endswith(".light.svg")],
    "LIGHT": [name[: -len(".light.svg")] for name in files if name.endswith(".light.svg")],
}
path = f"{ASSETS}/logos.js"
js = open(path).read()
for name, slugs in lists.items():
    items = textwrap.fill(" ".join(f'"{slug}",' for slug in slugs), 117, initial_indent="  ", subsequent_indent="  ")
    js, found = re.subn(rf"const {name} = new Set\(\[.*?\]\);", lambda _: f"const {name} = new Set([\n{items}\n]);", js, count=1, flags=re.S)
    assert found, f"{path}: no {name} list to write"
open(path, "w").write(js)
print(f"{path}: {len(files)} logo files")
PY
