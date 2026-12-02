#!/usr/bin/env bash
#
# Opens the game's sounds into assets/sounds/ on a machine that builds from
# the repository, which has them only locked (`lock_sounds.sh` says why,
# and how). Codemagic runs it before the app is built (codemagic.yaml):
#
#     bash mobile/ios/unlock_sounds.sh
#
# The key is the private key the app is signed with, which that build has
# as CERTIFICATE_PRIVATE_KEY (the `code-signing` group). Should the sounds
# ever be locked to a key of their own, that build is given it as
# RT_SOUNDS_KEY, which is looked at first; and on a PC it is the key's file,
# named: `unlock_sounds.sh <key file>`. With no key, with another key than
# the sounds were locked to, or with a sound that does not come out as it
# went in, it stops, and the build with it: an app built without its sounds
# is built all the same, plays nothing at all, and looks finished.
#
# `RT_SOUNDS_TO=<folder>` opens them under that folder and not assets/, to
# try it out without touching the sounds a PC has.
#
# Written for what a Mac has of itself: bash 3.2, LibreSSL's openssl, od,
# tr, cut. Nothing of the key is printed.

set -euo pipefail

REPO="$(cd "$(dirname "$0")/../.." && pwd)"
FROM="$REPO/mobile/ios/sounds"
TO="${RT_SOUNDS_TO:-$REPO/assets}"

if [ ! -f "$FROM/list" ] || [ ! -f "$FROM/key.pub.pem" ]; then
    echo "error: no locked sounds in $FROM" >&2
    exit 1
fi

# A folder of its own that nobody else on the machine can read, gone as
# this ends: the key is written there for openssl to read.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
chmod 700 "$work"

if [ -n "${1-}" ]; then
    if [ ! -f "$1" ]; then
        echo "error: no key file $1" >&2
        exit 1
    fi
    tr -d '\r' < "$1" > "$work/private"
elif [ -n "${RT_SOUNDS_KEY-}" ]; then
    printf '%s\n' "$RT_SOUNDS_KEY" | tr -d '\r' > "$work/private"
elif [ -n "${CERTIFICATE_PRIVATE_KEY-}" ]; then
    printf '%s\n' "$CERTIFICATE_PRIVATE_KEY" | tr -d '\r' > "$work/private"
else
    echo "error: no key to open the sounds with: neither RT_SOUNDS_KEY nor CERTIFICATE_PRIVATE_KEY is set (codemagic.yaml's code-signing group), and no key file was named" >&2
    exit 1
fi

# Is it the key they were locked to? Its public half, without its first and
# last lines and its line breaks, is that key's, letter for letter.
if ! openssl pkey -in "$work/private" -pubout -out "$work/public" 2> /dev/null; then
    if ! openssl rsa -in "$work/private" -pubout -out "$work/public" 2> /dev/null; then
        echo "error: the key does not read as a private key" >&2
        exit 1
    fi
fi
letters() { grep -v '^-----' "$1" | tr -d '[:space:]'; }
if [ "$(letters "$work/public")" != "$(letters "$FROM/key.pub.pem")" ]; then
    echo "error: the sounds are locked to another key than the one this build has (mobile/ios/sounds/key.pub.pem is the public half of theirs). Either give this build the key they are locked to, whole, as a secret variable RT_SOUNDS_KEY in Codemagic's code-signing group; or, on the PC that has the sounds, lock them afresh to a key this build has: mobile/ios/lock_sounds.sh says how. IOS.md, 'The sounds'" >&2
    exit 1
fi

tr -d '\r' < "$FROM/list" > "$work/list"
opened=0
while read -r hash path; do
    [ -n "$hash" ] || continue
    case "$path" in
        sounds/*) ;;
        *)
            echo "error: the list names $path, which is not under sounds/" >&2
            exit 1
            ;;
    esac
    case "$path" in
        *..*)
            echo "error: the list names $path" >&2
            exit 1
            ;;
    esac
    name="${hash:0:24}"
    # Its own key and first block, 48 bytes, which only this key opens.
    if [ ! -f "$FROM/$name.key" ] || [ ! -f "$FROM/$name.locked" ]; then
        echo "error: $path is on the list and not in $FROM: lock the sounds again (mobile/ios/lock_sounds.sh) and commit all of that folder" >&2
        exit 1
    fi
    if ! openssl pkeyutl -decrypt -inkey "$work/private" -pkeyopt rsa_padding_mode:oaep \
        -in "$FROM/$name.key" -out "$work/own" 2> /dev/null; then
        # (An openssl that has no pkeyutl, or not that way of asking.)
        if ! openssl rsautl -decrypt -oaep -inkey "$work/private" -in "$FROM/$name.key" -out "$work/own" 2> /dev/null; then
            echo "error: the key of $path did not open, though the build's key is the one it was locked to: this machine's openssl ($(openssl version 2>&1)) may not open what the PC's locked" >&2
            exit 1
        fi
    fi
    hex="$(od -An -v -tx1 "$work/own" | tr -d '[:space:]')"
    if [ "${#hex}" -ne 96 ]; then
        echo "error: the key of $path did not open" >&2
        exit 1
    fi
    if ! openssl enc -d -aes-256-cbc -K "${hex:0:64}" -iv "${hex:64:32}" \
        -in "$FROM/$name.locked" -out "$work/sound" 2> /dev/null; then
        echo "error: $path did not open with its own key: its locked copy is not as it was locked (mobile/ios/lock_sounds.sh locks it again)" >&2
        exit 1
    fi
    # (Read in and its last word taken: every openssl says the hash last,
    # whatever it says before it.)
    if [ "$(openssl dgst -sha256 < "$work/sound" | awk '{ print $NF }')" != "$hash" ]; then
        echo "error: $path did not come out as it went in" >&2
        exit 1
    fi
    mkdir -p "$(dirname "$TO/$path")"
    cp "$work/sound" "$TO/$path"
    opened=$((opened + 1))
done < "$work/list"

if [ "$opened" -eq 0 ]; then
    echo "error: the list of locked sounds is empty" >&2
    exit 1
fi
echo "$opened sounds opened into $TO/sounds"
