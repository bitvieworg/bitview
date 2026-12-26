#!/bin/bash
set -eo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$SCRIPT_DIR/.."

cd "$ROOT_DIR"

# Only that cargo has a token (crates.io documents no way to test one short of publishing, and answers this for any), and that
# the site's pictures and films fit crates.
if [ "${1:-}" = --check ]; then
    cargo owner --list bitviewd >/dev/null
    bun scripts/pack-website.mjs
    exit 0
fi

wait_for_crates_io_rate_limit() {
    local publish_log="$1"

    if ! grep -q "429 Too Many Requests" "$publish_log"; then
        return 1
    fi

    local retry_at
    retry_at=$(
        grep -Eo 'Please try again after [[:alpha:]]{3}, [0-9]{2} [[:alpha:]]{3} [0-9]{4} [0-9]{2}:[0-9]{2}:[0-9]{2} GMT' "$publish_log" |
            tail -1 |
            sed 's/^Please try again after //' || true
    )

    if [ -z "$retry_at" ]; then
        echo "crates.io rate limit response did not include a retry time" >&2
        return 1
    fi

    local retry_epoch
    if retry_epoch=$(LC_ALL=C date -j -f '%a, %d %b %Y %H:%M:%S %Z' "$retry_at" '+%s' 2>/dev/null); then
        :
    elif retry_epoch=$(LC_ALL=C date -d "$retry_at" '+%s' 2>/dev/null); then
        :
    else
        echo "Could not parse crates.io retry time: $retry_at" >&2
        return 1
    fi

    local wait_seconds
    wait_seconds=$((retry_epoch - $(date '+%s') + 5))
    if [ "$wait_seconds" -lt 1 ]; then
        wait_seconds=1
    fi

    echo "crates.io rate limit reached; retrying after $retry_at (${wait_seconds}s)"
    sleep "$wait_seconds"
}

# A resumed release publishes from its tag's commit, which quick-release checked HEAD is: on an
# allowed branch, or detached, where cargo-release names the branch HEAD (the flag replaces the
# configured branches, so it's passed only then).
RESUME_ARGS=()
if [ "${RELEASE_RESUME:-false}" = true ] && [ "$(git rev-parse --abbrev-ref HEAD)" = HEAD ]; then
    RESUME_ARGS=(--allow-branch HEAD)
fi

publish_release_selection() {
    local label="$1"
    shift

    local publish_log
    while true; do
        publish_log=$(mktemp -t brk-rust-publish)

        if CARGO_TERM_COLOR=always cargo release publish "$@" ${RESUME_ARGS[@]+"${RESUME_ARGS[@]}"} --execute --no-confirm 2>&1 | tee "$publish_log"; then
            rm -f "$publish_log"
            return 0
        elif ! grep -q "uncommitted changes detected" "$publish_log" &&
            grep -q "disabled due to previous publish" "$publish_log" &&
            grep -q "no packages selected" "$publish_log"; then
            echo "$label is already published; skipping"
            rm -f "$publish_log"
            return 0
        elif wait_for_crates_io_rate_limit "$publish_log"; then
            rm -f "$publish_log"
        else
            rm -f "$publish_log"
            return 1
        fi
    done
}

# Crates published a moment ago must resolve while the next one is packaged,
# so .cargo/config.toml's minimum publish age is off for this script.
export CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow

# bitview_website embeds ignored assets through symlinks, so Cargo requires
# --allow-dirty even when the Git worktree itself is clean. Publish its
# workspace dependencies first so Cargo can resolve the packaged crate.
publish_release_selection "bitview_logger" --package bitview_logger
publish_release_selection "bitview_http" --package bitview_http

PUBLISH_LOG=$(mktemp -t brk-rust-publish)
PACKING=$(mktemp -d -t brk-rust-packing)
BITVIEWD_MANIFEST=crates/bitviewd/Cargo.toml
# The files changed for a packaging only are kept first, and put back: also when a publish fails or the script is interrupted.
keep() {
    mkdir -p "$PACKING/kept"
    tar -cf "$PACKING/kept/tree.tar" "$@"
}
put_back() {
    if [ -f "$PACKING/kept/tree.tar" ]; then
        tar -xf "$PACKING/kept/tree.tar"
        rm "$PACKING/kept/tree.tar"
    fi
}
restore() {
    put_back
    rm -rf "$PUBLISH_LOG" "${PACKING:?}"
}
trap restore EXIT

publish_allow_dirty() {
    local package="$1"
    shift
    while true; do
        if CARGO_TERM_COLOR=always cargo publish --package "$package" --allow-dirty "$@" 2>&1 | tee "$PUBLISH_LOG"; then
            return 0
        elif grep -q "already exists on" "$PUBLISH_LOG"; then
            echo "$package is already published; skipping"
            return 0
        elif wait_for_crates_io_rate_limit "$PUBLISH_LOG"; then
            :
        else
            exit 1
        fi
    done
}

# Its pictures and films first, in crates made here (README.md there, "On crates.io"): it asks for them only as it is packed,
# so its manifest, media.rs and the lock change for that and are put back.
bun scripts/pack-website.mjs "$PACKING/media"
for media in "$PACKING"/media/[0-9]*/; do
    publish_allow_dirty bitview_website_media --manifest-path "${media}Cargo.toml"
done
keep crates/bitview_website/Cargo.toml crates/bitview_website/media.rs Cargo.lock
cp "$PACKING"/media/bitview_website/* crates/bitview_website/
publish_allow_dirty bitview_website
put_back

publish_release_selection "Rust workspace" --workspace --exclude bitviewd --exclude bitview_website

# Cargo drops the workspace's [profile] tables from a package, and `cargo install bitviewd` builds with
# the package's own: a self-hoster would get no LTO, 16 codegen units and unwinding panics, where prod
# is fat, one unit and panic=abort. The root's release profile is the only copy in the tree; it is
# appended to bitviewd's manifest for packaging only (published outside cargo-release, which
# refuses a dirty tree), and restore() puts the manifest back.
if grep -q '^\[profile' "$BITVIEWD_MANIFEST"; then
    echo "$BITVIEWD_MANIFEST has a [profile] table: the root's release profile is the only copy" >&2
    exit 1
fi
keep "$BITVIEWD_MANIFEST"
release_profile=$(awk '/^\[profile\.release\]$/ { on = 1 } on && /^\[/ && !/^\[profile\.release\]$/ { exit } on' Cargo.toml)
[ -n "$release_profile" ] || { echo "Cargo.toml has no [profile.release]" >&2; exit 1; }
printf '\n%s\n' "$release_profile" >>"$BITVIEWD_MANIFEST"
publish_allow_dirty bitviewd

echo "Rust packages published"
