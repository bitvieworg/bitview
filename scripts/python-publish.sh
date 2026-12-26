#!/bin/bash
# The Python client on PyPI, with a token limited to its project, in the keychain (keychain.sh).
#   python-publish.sh --key FILE   puts the token FILE holds into the keychain
#   python-publish.sh --check      whether there is one
#   python-publish.sh VERSION      builds and uploads what PyPI lacks of it
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
source "$ROOT_DIR/scripts/keychain.sh"

token() {
    keychain_read "$RELEASE_KEYS" pypi || { echo "No PyPI token in the keychain: make one for the project bitview-client, then $0 --key FILE" >&2; exit 1; }
}

case "${1:-}" in
    --key)
        key=$(tr -d '[:space:]' <"${2:?FILE}")
        [[ "$key" == pypi-* ]] || { echo "$2 holds no PyPI token (they begin with pypi-)" >&2; exit 1; }
        keychain_write pypi "$key"
        echo "PyPI's token is in the keychain"
        exit 0
        ;;
    --check) token >/dev/null; exit 0 ;;
    "" | -*) sed -n '3,5s/^#  *//p' "$0" >&2; exit 1 ;;
esac
VERSION="$1"

cd "$ROOT_DIR/packages/bitview_client"

# The release's own commit sets both (cargo-release: bitviewd's replacement, bindgen's hook): what's
# published is what's tagged.
PROJECT=$(sed -n 's/^version = "\([^"]*\)"/\1/p' pyproject.toml)
CONSTANT=$(sed -n '/VERSION = "v/{s/.*VERSION = "v\([^"]*\)".*/\1/p;q;}' bitview_client/__init__.py)
if [ "$PROJECT" != "$VERSION" ] || [ "$CONSTANT" != "$VERSION" ]; then
    echo "pyproject.toml ($PROJECT) or __init__.py VERSION ($CONSTANT) isn't $VERSION: the release commit sets them (cargo release)" >&2
    exit 1
fi

rm -rf dist
uv build
# The same commit builds the same bytes, so a second run skips the files PyPI has.
key=$(token)
UV_PUBLISH_TOKEN="$key" uv publish --check-url https://pypi.org/simple/
