#!/bin/bash
set -euo pipefail

# The npm packages, published with nobody present: by a token in this Mac's keychain (keychain.sh) that npm lets publish
# without a second step. Where npm refuses that for a package, its version is staged, and the owner approves it on npmjs.com.
#
#   js-publish.sh --check [<version>]  make sure the keychain holds a token that works, making one if not (with a
#                                      version: only if some package still lacks it)
#   js-publish.sh <version>            publish what isn't on the registry yet; send the approval link for what was staged
#   js-publish.sh --wait <version>     wait until all of them can be installed
#
# npm ends this kind of token on 28 February 2027, and it lasts 90 days at most. Making one takes two links the owner opens
# within DEADLINE (a web sign-in, then the token's 2FA) and the account password, kept in the keychain (service npmjs.com, the
# package's maintainer as account). Each link goes to RELEASE_NOTIFY (a command taking the text) the moment npm prints it. Its
# default skips ping's link check: the check's GET would use up a one-time sign-in or approval link.

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
source "$ROOT_DIR/scripts/keychain.sh"
# What a release downloads, exact. npm ships its dependencies inside and TypeScript has none, so nothing else comes along.
NPM=npm@12.2.3
TSC=typescript@5.9.3
# bitview-motion before bitview-charts, which imports it: tsc reads the charts' imports of it from its declarations.
PACKAGE_DIRS=("$ROOT_DIR/modules/bitview-client" "$ROOT_DIR/modules/quickmatch-js" "$ROOT_DIR/modules/bitview-motion" "$ROOT_DIR/modules/bitview-charts")
REGISTRY="${npm_config_registry:-https://registry.npmjs.org}"
REGISTRY="${REGISTRY%/}"
RELEASE_NOTIFY="${RELEASE_NOTIFY-$HOME/Developer/brain/tools/ping --now --no-link-check}"
DEADLINE=270             # s per link: under the 300 s after which npm's web sign-in falls back to a username prompt
WAIT_DEADLINE=3600       # s
export npm_config_logs_max=0 # (npm keeps no log of its runs: some of them handle a token)

MODE=publish
case "${1:-}" in
    --check | --wait) MODE="${1#--}" && shift ;;
esac
VERSION="${1:-}"
if [ -z "$VERSION" ] && [ "$MODE" != check ]; then
    echo "Usage: $0 --check [<version>] | [--wait] <version>" >&2
    exit 1
fi

NAMES=()
for dir in "${PACKAGE_DIRS[@]}"; do
    NAMES+=("$(jq -er .name "$dir/package.json")")
done

# (On stderr: with_link's stdout is what npm said.)
notify() {
    echo "$1" >&2
    if [ -n "$RELEASE_NOTIFY" ]; then
        $RELEASE_NOTIFY "$1" >&2 || echo "npm: ping failed, the link is in this log" >&2
    fi
}

registry_status() {
    curl -s --max-time 20 -o /dev/null -w '%{http_code}' "$REGISTRY/$1" || true
}

# Whether the registry has a path (a package, or one of its versions). Only its 404 means no (a version that is staged, or
# that npm still scans, is 404 too): auth or network failures stop the release rather than be mistaken for an absence.
on_registry() {
    local status
    status=$(registry_status "$1")
    case "$status" in
        200) return 0 ;;
        404) return 1 ;;
        *) echo "Could not check whether $1 is on the registry (HTTP $status)" >&2; exit 1 ;;
    esac
}

find_pending() {
    PENDING=()
    local i
    for i in "${!NAMES[@]}"; do
        if on_registry "${NAMES[$i]}/$VERSION"; then
            echo "${NAMES[$i]}@$VERSION already published; skipping"
        else
            PENDING+=("$i")
        fi
    done
}

# The account: the package's one maintainer, which npm view gives without a sign-in.
maintainer() {
    bunx "$NPM" view "${NAMES[0]}" maintainers --json | jq -er 'if type == "array" and length == 1 then .[0] | sub(" <.*"; "") else error("not one maintainer") end' ||
        { echo "npm: no single maintainer of ${NAMES[0]}" >&2; exit 1; }
}

token=""
CONFIG=""    # an npm config that names the variable the token is in, not the token
SESSION=""   # the sign-in's npm config, while a token is made
cleanup() {
    end_session
    [ -z "$CONFIG" ] || rm -f "$CONFIG"
    clear_made
}

# Ends the sign-in's session, whose token has full power for two hours: `npm logout` has the registry revoke it.
end_session() {
    [ -n "$SESSION" ] || return 0
    if grep -q _authToken "$SESSION"; then
        npm_config_userconfig="$SESSION" timeout 60 bunx "$NPM" logout >/dev/null 2>&1 ||
            echo "npm: the sign-in's session was not revoked: it ends by itself within two hours, or under Access Tokens on npmjs.com" >&2
    fi
    rm -f "$SESSION"
    SESSION=""
}

# Runs npm with the token, in this one command's environment.
with_token() {
    NPM_TOKEN="$token" npm_config_userconfig="$CONFIG" bunx "$NPM" "$@" </dev/null
}

# What npm complained of, without the sign-in links it offers.
complaint() {
    printf '%s\n' "$1" | grep 'npm error' | grep -vE 'error +https?://' | head -8 >&2 || true
}

# Whether npm takes the token, asked for every package there is (a name with no package yet can't be asked). An answer that
# isn't a refusal stops here: a new token, and the owner's two links, wouldn't help.
token_works() {
    local name said
    [ -n "$token" ] || return 1
    for name in "${NAMES[@]}"; do
        on_registry "$name" || continue
        said=$(with_token stage list "$name" --json 2>&1) && continue
        case "$said" in
            *"code E401"* | *"code E403"* | *"code E404"*) return 1 ;;
        esac
        echo "npm: the token couldn't be tried on $name:" >&2
        complaint "$said"
        exit 1
    done
}

# Prints npm's output, each link of it sent as it appears.
send_links() {
    local line
    while IFS= read -r line; do
        line="${line%$'\r'}"
        printf '%s\n' "$line"
        # The link stands alone on its line, boxed for 2FA ("| <url> |"); notices only mention links.
        if [[ "$line" =~ ^\|?[[:space:]]*(https?://[^[:space:]|]+)[[:space:]]*\|?$ ]]; then
            notify "npm $1, open within $((DEADLINE / 60)) min: ${BASH_REMATCH[1]}"
        fi
    done
}

# Runs one npm step of the sign-in's session that waits on a link, and prints its output, which may hold a token: it is kept
# in a variable, never on screen. npm asks for 2FA in a browser only when stdin and stdout are terminals, hence the pty;
# --browser=false keeps it from waiting for ENTER and opening the link on this machine. The password, given only for
# the token step, is in npm's environment alone, not this shell's or the notifier's. (timeout -f: npm stays in this script's
# process group, so what stops the script stops npm too, before it can write a session nobody would end.)
with_link() {
    local step="$1" password="$2" said status=0
    shift 2
    said=$(npm_config_password="$password" npm_config_userconfig="$SESSION" timeout -f "$DEADLINE" script -q /dev/null bunx "$NPM" "$@" --browser=false --color=false --progress=false </dev/null | send_links "$step") || status=$?
    case "$status" in
        0) printf '%s\n' "$said" ;;
        124) echo "npm $step: not approved within $DEADLINE s" >&2; return 1 ;;
        *) echo "npm $step failed (exit $status):" >&2; printf '%s\n' "$said" | grep -v 'Created token' >&2; return 1 ;;
    esac
}

ensure_token() {
    CONFIG=$(mktemp -t js-publish)
    # shellcheck disable=SC2016 # (npm fills the variable in)
    printf '//%s/:_authToken=${NPM_TOKEN}\n' "${REGISTRY#*://}" >"$CONFIG"
    token=$(keychain_read "$RELEASE_KEYS" npm) || [ $? = 44 ] || exit 1
    if token_works; then
        return
    fi
    local user password name said status=0
    user=$(maintainer)
    # Read before any link is sent, so a refusal costs the owner no tap.
    password=$(keychain_read npmjs.com "$user") || status=$?
    [ "$status" != 44 ] || echo "npm password not in keychain (service npmjs.com)" >&2
    [ "$status" = 0 ] || exit 1
    # A token limited to named packages can't name one that doesn't exist yet: until all four do, it is for all of the account's.
    local scope=("${NAMES[@]/#/--packages=}")
    for name in "${NAMES[@]}"; do
        on_registry "$name" || scope=(--packages-all)
    done

    SESSION=$(mktemp -t js-publish-session)
    with_link "sign-in" "" login --auth-type=web >/dev/null
    # Not --json: npm holds a JSON answer's 2FA link back until the command ends. Token names are unique per account.
    said=$(with_link "token approval" "$password" token create --name "release $(date +%FT%H%M%S)" \
        "${scope[@]}" --packages-and-scopes-permission read-write --bypass-2fa --expires 90)
    # Not anchored: script(1) writes ^D and backspaces ahead of the command's first byte.
    token=$(printf '%s\n' "$said" | sed -n 's/.*Created token \([^[:space:]]*\).*/\1/p' | tail -1)
    if [ -z "$token" ]; then
        echo "npm token approval: no token in npm's answer" >&2
        exit 1
    fi
    keychain_write npm "$token"
    end_session

    token_works || { echo "npm: refuses the token it just made" >&2; exit 1; }
    echo "npm: a token that publishes ${scope[*]#--} is in the keychain, for 90 days"
}

if [ "$MODE" = wait ]; then
    # Any answer but 200 (a 5xx, a 429, the network) is "not yet" until the deadline.
    deadline=$((SECONDS + WAIT_DEADLINE))
    for name in "${NAMES[@]}"; do
        until [ "$(registry_status "$name/$VERSION")" = 200 ]; do
            if [ "$SECONDS" -ge "$deadline" ]; then
                echo "npm: $name@$VERSION can't be installed after $((WAIT_DEADLINE / 60)) min: npm still scans it, or it waits for an approval" >&2
                exit 1
            fi
            sleep 20
        done
        echo "$name@$VERSION is published"
    done
    exit 0
fi

if [ -n "$VERSION" ]; then
    # The packages follow the workspace release version, set in the release's own commit (cargo-release:
    # bindgen's hook and bitviewd's replacements): what's published is what's tagged.
    bun run - "$VERSION" "${PACKAGE_DIRS[@]}" <<'JS'
import { readFileSync } from 'node:fs';
const [version, ...dirs] = process.argv.slice(2);
const stale = (what, found) => {
  throw new Error(`${what} is at ${found}, not ${version}: the release commit sets it (cargo release)`);
};
const manifests = dirs.map((dir) => JSON.parse(readFileSync(`${dir}/package.json`, 'utf8')));
for (const [i, { version: found }] of manifests.entries()) {
  if (found !== version) stale(`${dirs[i]}/package.json`, found);
}
// A package's dependency on another of these is that package's version, exactly.
const ours = new Set(manifests.map(({ name }) => name));
for (const { name, dependencies = {} } of manifests) {
  for (const [dep, wanted] of Object.entries(dependencies)) {
    if (ours.has(dep) && wanted !== version) stale(`${name}'s dependency ${dep}`, wanted);
  }
}
const constant = readFileSync(`${dirs[0]}/index.js`, 'utf8').match(/VERSION = "v([^"]*)"/)?.[1];
if (constant !== version) stale(`${dirs[0]}/index.js VERSION`, constant);
JS
fi

# Nothing left to publish needs no token, and so no tap.
if [ -n "$VERSION" ]; then
    find_pending
    if [ ${#PENDING[@]} -eq 0 ]; then
        exit 0
    fi
fi

# The JSDoc of each package whose package.json names `types`, type-checked before the token, so --check stops on a type
# error before anyone is asked to tap. Publishing also writes the declarations TypeScript users read. All of a package's
# .d.ts are tsc's (gitignored); a second run's tsc would take the first one's as inputs and refuse to overwrite them, so
# they are cleared first. Every top-level module is an entry: the packages export them. A package's imports of a sibling
# (the charts' of bitview-motion) resolve to its declarations, made first, so each package's come out in its own folder.
TYPED_DIRS=()
for dir in "${PACKAGE_DIRS[@]}"; do
    if jq -e 'has("types")' "$dir/package.json" >/dev/null; then
        TYPED_DIRS+=("$dir")
    fi
done
# What is made only for the packages: the declarations, and the licence (npm leaves links out of a package).
clear_made() {
    local dir
    for dir in "${TYPED_DIRS[@]}"; do
        find "$dir" -name '*.d.ts' -delete
    done
    for dir in "${PACKAGE_DIRS[@]}"; do
        rm -f "$dir/LICENSE"
    done
}
trap cleanup EXIT
clear_made
if [ "$MODE" = check ]; then
    emit=(--noEmit)
else
    emit=(--declaration --emitDeclarationOnly --outDir .)
fi
for dir in "${TYPED_DIRS[@]}"; do
    (cd "$dir" && bunx --bun -p "$TSC" tsc ./*.js --allowJs --checkJs --strict --target ESNext --module ESNext --skipLibCheck "${emit[@]}")
done

ensure_token
if [ "$MODE" = check ]; then
    exit 0
fi

case "$VERSION" in
    *-alpha*) TAG=alpha ;;
    *-beta*) TAG=beta ;;
    *-rc*) TAG=rc ;;
    *) TAG=latest ;;
esac

STAGED=""
for i in "${PENDING[@]}"; do
    name="${NAMES[$i]}"
    cd "${PACKAGE_DIRS[$i]}"
    cp "$ROOT_DIR/LICENSE" .
    # An earlier run may have staged it. (A name with no package yet has no list.)
    staged='[]'
    if on_registry "$name"; then
        staged=$(with_token stage list "$name" --json)
    fi
    if jq -e --arg v "$VERSION" 'any(.[]; .version == $v)' <<<"$staged" >/dev/null; then
        echo "$name@$VERSION is staged already"
        STAGED+="$name@$VERSION "
        continue
    fi
    if said=$(with_token publish --access public --tag "$TAG" 2>&1); then
        echo "$name@$VERSION is with npm, which scans it before anybody can install it"
        continue
    fi
    case "$said" in
        *"annot publish over"*) echo "$name@$VERSION is with npm already, which still scans it"; continue ;;
        *"code E403"* | *"code EOTP"*) echo "npm doesn't let the token publish $name:" >&2 ;;
        *) echo "npm: $name@$VERSION was not published:" >&2; complaint "$said"; exit 1 ;;
    esac
    complaint "$said"
    echo "Staging $name@$VERSION ($TAG)"
    with_token stage publish --access public --tag "$TAG"
    STAGED+="$name@$VERSION "
done

if [ -n "$STAGED" ]; then
    user=$(maintainer)
    notify "npm: approve ${STAGED}under Staged Packages: https://www.npmjs.com/settings/$user/packages"
fi
