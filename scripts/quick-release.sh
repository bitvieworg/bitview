#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$SCRIPT_DIR/.."

echo "=== Bitview Quick Release ==="
echo ""

if [ -z "$1" ]; then
    echo "Usage: $0 <version|bump> <commit, in full> | <version> (to resume it from its tag)"
    echo "Examples:"
    echo "  $0 0.1.0-alpha.3 <commit>"
    echo "  $0 patch <commit>"
    echo "  $0 minor <commit>"
    echo "  $0 major <commit>"
    exit 1
fi

RELEASE_ARG="$1"
COMMIT="$2"
echo "Release argument: $RELEASE_ARG"
echo ""

# npm and PyPI drop build metadata, and cargo-release's `{{version}}` leaves it out: the packages
# would disagree on their version.
case "$RELEASE_ARG" in
    *+*)
        echo "Build metadata (+...) isn't supported: npm, PyPI and the manifests would disagree"
        exit 1
        ;;
esac

CURRENT_VERSION=$(sed -n 's/^package\.version = "\([^"]*\)"/\1/p' "$ROOT_DIR/Cargo.toml")
RESUME_RELEASE=false

if [ "$RELEASE_ARG" = "$CURRENT_VERSION" ] &&
    git -C "$ROOT_DIR" rev-parse --verify --quiet "refs/tags/v$CURRENT_VERSION" >/dev/null; then
    RESUME_RELEASE=true
    # What's published is what's tagged: only from the tagged commit itself.
    if [ "$(git -C "$ROOT_DIR" rev-parse HEAD)" != "$(git -C "$ROOT_DIR" rev-parse "v$CURRENT_VERSION^{commit}")" ]; then
        echo "HEAD isn't v$CURRENT_VERSION's commit: check it out (git checkout v$CURRENT_VERSION) to resume"
        exit 1
    fi
    echo "Resuming v$CURRENT_VERSION"
    echo ""
fi

# The commit released is the one named, in full: HEAD or a branch's name would pass whatever is checked out. Other
# sessions commit in this checkout, so it's checked here and again after the builds, right before the tag.
head_is_commit() {
    local head
    head=$(git -C "$ROOT_DIR" rev-parse HEAD)
    if [ "$head" != "$COMMIT" ]; then
        echo "HEAD is $head, not the commit to release (${COMMIT:-none given})"
        exit 1
    fi
}
if [ "$RESUME_RELEASE" = false ]; then
    head_is_commit
fi

# A release commits and tags what's in the tree, and publishes what's tagged: only from a clean one
# (other work in this checkout would ride along), resumed or not.
if [ -n "$(git -C "$ROOT_DIR" status --porcelain)" ]; then
    echo "The working tree has changes: commit or move them first"
    exit 1
fi

# main follows each release, by fast-forward only (branch protection refuses a force push): checked here, before
# anything is published, against HEAD, which the release commit descends from, and moved last.
fast_forwards_main() {
    git -C "$ROOT_DIR" fetch -q origin refs/heads/main:refs/remotes/origin/main
    git -C "$ROOT_DIR" merge-base --is-ancestor origin/main "$1" || {
        echo "origin main ($(git -C "$ROOT_DIR" rev-parse --short origin/main)) isn't an ancestor of $(git -C "$ROOT_DIR" rev-parse --short "$1"): main can't fast-forward to the release"
        exit 1
    }
}
fast_forwards_main HEAD

# Each publisher reads its token from that tool's own store; here, before anything is tagged or published, each is
# checked, cheapest first: npm's may need the owner's taps.
echo "=== Checking credentials ==="
echo ""

echo "--- PyPI ---"
"$SCRIPT_DIR/python-publish.sh" --check
echo "OK"
echo ""

echo "--- crates.io ---"
"$SCRIPT_DIR/rust-publish.sh" --check
echo "OK"
echo ""

echo "--- MCP Registry ---"
# With the manifest as it is now: the release commit changes only its version.
"$SCRIPT_DIR/mcp-publish.sh" --check "$CURRENT_VERSION"
echo "OK"
echo ""

echo "--- npm ---"
# A resume whose packages are all out needs no token, so no tap.
if [ "$RESUME_RELEASE" = true ]; then
    "$SCRIPT_DIR/js-publish.sh" --check "$CURRENT_VERSION"
else
    "$SCRIPT_DIR/js-publish.sh" --check
fi
echo "OK"
echo ""

if [ "$RESUME_RELEASE" = false ]; then
    echo "=== Building ==="
    echo ""

    echo "--- Generated bindings ---"
    cd "$ROOT_DIR"
    # Only before the tag: cargo release's hook writes them again at the new version, so stale ones would be tagged
    # without having been read, and a tag's commit, which a resume runs from, holds what the hook wrote.
    cargo bindgen -- --check
    echo ""

    echo "--- Rust ---"
    cargo build --workspace --release
    echo ""

    echo "--- JavaScript ---"
    cd "$ROOT_DIR/modules/bitview-client"
    # JavaScript needs no build step; importing checks the generated module (its types: js-publish.sh --check, above).
    bun -e "await import('./index.js')"
    echo "OK"
    echo ""

    echo "--- Python ---"
    cd "$ROOT_DIR/packages/bitview_client"
    uv build
    echo ""
fi

echo "=== Rust release ==="
echo ""

cd "$ROOT_DIR"

if [ "$RESUME_RELEASE" = true ]; then
    echo "Version v$CURRENT_VERSION and its tag already exist; skipping version bump and tag"
    VERSION="$CURRENT_VERSION"
else
    head_is_commit
    # Version bump, commit and tag, then one push of the branch and the tag to origin: GitHub never lets a pushed tag
    # move or go, so what can fail is checked above. Nothing is published yet.
    cargo release "$RELEASE_ARG" --execute --no-publish --no-confirm
    VERSION=$(grep '^package.version' "$ROOT_DIR/Cargo.toml" | sed 's/.*= *"//' | sed 's/".*//')
fi

# From the tag on, a stop resumes from it: every step skips what's already out.
trap '[ $? -eq 0 ] || echo "Stopped. Resume with: git checkout v$VERSION && scripts/quick-release.sh $VERSION" >&2' EXIT

# Publish crates, skipping versions already available in the registry. A resume runs from the tag's
# own commit (checked above), detached HEAD included.
RELEASE_RESUME="$RESUME_RELEASE" "$SCRIPT_DIR/rust-publish.sh"

echo ""
echo "Released Rust crates at version: $VERSION"

echo ""
echo "=== JavaScript packages: staged for approval ==="
"$SCRIPT_DIR/js-publish.sh" "$VERSION"
echo ""

echo ""
echo "=== Python package ==="
"$SCRIPT_DIR/python-publish.sh" "$VERSION"
echo ""

echo ""
echo "=== MCP Registry ==="
"$SCRIPT_DIR/mcp-publish.sh" "$VERSION"
echo ""

echo "=== main ==="
TAGGED=$(git -C "$ROOT_DIR" rev-parse "v$VERSION^{commit}")
fast_forwards_main "$TAGGED"
git -C "$ROOT_DIR" push origin "$TAGGED:refs/heads/main"
echo ""

echo "=== JavaScript packages: waiting for approval ==="
"$SCRIPT_DIR/js-publish.sh" --wait "$VERSION"
echo ""

echo "Released v$VERSION"
