# shellcheck shell=bash
# The release's keys in this Mac's login keychain, for the scripts beside it (sourced). A key is never in a file, a log or a
# process's arguments: it goes in on stdin, and comes out into the environment of the one command that needs it.
RELEASE_KEYS=bitview-release # (the service; npm and pypi are its accounts)

# keychain_read SERVICE ACCOUNT: prints it. 44 when there is none; any other failure says why.
keychain_read() {
    local key status=0
    # (A locked keychain, or a question nobody answers, never returns by itself.)
    key=$(timeout 30 security find-generic-password -s "$1" -a "$2" -w 2>/dev/null) || status=$?
    case "$status" in
        0) printf '%s\n' "$key" ;;
        44) return 44 ;;
        124) echo "$1 $2: no answer from the keychain in 30 s (locked, or a question on the screen)" >&2; return 1 ;;
        *) echo "$1 $2: the keychain can't be read (security exit $status)" >&2; return 1 ;;
    esac
}

# keychain_write ACCOUNT KEY: puts a release key in, over the one there.
keychain_write() {
    [[ "$2" =~ ^[A-Za-z0-9_-]+$ ]] || { echo "$1: that is not a token" >&2; return 1; }
    printf 'add-generic-password -U -s %s -a %s -w %s\n' "$RELEASE_KEYS" "$1" "$2" | timeout 30 security -i >/dev/null 2>&1 || true
    # (security -i answers 0 whatever its commands did: what is there now says it.)
    [ "$(keychain_read "$RELEASE_KEYS" "$1")" = "$2" ] || { echo "$1: the keychain didn't take the token" >&2; return 1; }
}
