#!/usr/bin/env bash
#
# Locks the game's sounds for a build made from the repository, which is
# the iPhone's, on Codemagic. Run it from Git Bash on the PC that has them,
# after putting in or changing anything under assets/sounds/:
#
#     bash mobile/ios/lock_sounds.sh
#
# The music and the sound effects are kept out of git as they are: the
# repository is public, and nobody has said they may be handed on
# (.gitignore). The APK is built on this PC and has them off its disk. A
# build from the repository had none, and the iPhone played nothing at all
# (Hajun, 2026-12-02: "they work perfectly on android, but not on iphone -
# i dont hear the music or the sfx at all").
#
# So each goes into the repository locked (mobile/ios/sounds/): under a key
# of its own, made here and kept nowhere (AES-256), and that key locked in
# its turn to the public half of the one private key the build machine
# already has, the one the app is signed with (CERTIFICATE_PRIVATE_KEY in
# codemagic.yaml; `sounds/key.pub.pem` is its public half, which is no
# secret). Nobody without that private key can open one of them.
# `unlock_sounds.sh` opens them there, before the app is built.
#
#     sounds/list            what each sound was, by its SHA-256, and where
#                            it goes under assets/
#     sounds/<name>.locked   the sound, locked
#     sounds/<name>.key      its own key, locked to the build's
#
# A sound that has not changed is left as it was locked, so that a new one
# adds only itself to the repository, and one no longer there is taken out.
# `--all` locks every one afresh, which is wanted after another key is put
# in `sounds/key.pub.pem` (from its public half as ssh-keygen wrote it:
# `ssh-keygen -e -m PKCS8 -f <key>.pub > mobile/ios/sounds/key.pub.pem`;
# the build then needs that key's private half, as CERTIFICATE_PRIVATE_KEY
# or as RT_SOUNDS_KEY: `unlock_sounds.sh`).
#
# To see that they open again, without touching the sounds here:
#
#     RT_SOUNDS_TO=<an empty folder> bash mobile/ios/unlock_sounds.sh <the private key's file>
#
# (The key is never to be put in the repository, nor printed.)
#
# `sound::tests::the_sounds_locked_for_the_iphone_are_the_ones_here` fails
# while a sound the game plays is not locked as it is on disk: run this.

set -euo pipefail

REPO="$(cd "$(dirname "$0")/../.." && pwd)"
FROM="$REPO/assets"
TO="$REPO/mobile/ios/sounds"
KEY="$TO/key.pub.pem"
LIST="$TO/list"

afresh=0
if [ "${1-}" = "--all" ]; then
    afresh=1
fi

if [ ! -d "$FROM/sounds" ]; then
    echo "error: no $FROM/sounds: this is not the PC that has the sounds" >&2
    exit 1
fi
if [ ! -f "$KEY" ]; then
    echo "error: no $KEY to lock them to" >&2
    exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# What was locked before, without the line endings Windows may have given
# the list as it was checked out.
if [ -f "$LIST" ]; then
    tr -d '\r' < "$LIST" > "$work/was"
else
    : > "$work/was"
fi

# Every sound there is, by the name the game loads it by ("sounds/Milk
# Tea.mp3"), in an order that is the same on any machine.
(cd "$FROM" && find sounds -type f \( -name '*.mp3' -o -name '*.wav' -o -name '*.ogg' -o -name '*.flac' \)) \
    | LC_ALL=C sort > "$work/sounds"

: > "$work/list"
all=0
fresh=0
while IFS= read -r path; do
    # (Read in and its last word taken: every openssl says the hash last,
    # whatever it says before it.)
    hash="$(openssl dgst -sha256 < "$FROM/$path" | awk '{ print $NF }')"
    if [ "${#hash}" -ne 64 ]; then
        echo "error: no SHA-256 of $path from openssl" >&2
        exit 1
    fi
    name="${hash:0:24}"
    if [ "$afresh" -eq 0 ] && [ -f "$TO/$name.locked" ] && [ -f "$TO/$name.key" ] \
        && grep -qxF "$hash  $path" "$work/was"; then
        : # as it was locked
    else
        # A key and a first block of its own, 32 and 16 bytes, from the
        # system's dice; locked to the build's key, they are 256 bytes.
        openssl rand -out "$work/own" 48
        hex="$(od -An -v -tx1 "$work/own" | tr -d '[:space:]')"
        openssl pkeyutl -encrypt -pubin -inkey "$KEY" -pkeyopt rsa_padding_mode:oaep \
            -in "$work/own" -out "$work/key"
        openssl enc -aes-256-cbc -K "${hex:0:64}" -iv "${hex:64:32}" \
            -in "$FROM/$path" -out "$work/locked"
        cp "$work/key" "$TO/$name.key"
        cp "$work/locked" "$TO/$name.locked"
        fresh=$((fresh + 1))
        echo "locked: $path"
    fi
    printf '%s  %s\n' "$hash" "$path" >> "$work/list"
    all=$((all + 1))
done < "$work/sounds"

if [ "$all" -eq 0 ]; then
    echo "error: no sounds under $FROM/sounds" >&2
    exit 1
fi

# What is locked and no longer a sound of the game's is taken out.
gone=0
for file in "$TO"/*.locked "$TO"/*.key; do
    [ -e "$file" ] || continue
    name="$(basename "$file")"
    name="${name%.*}"
    if ! cut -c1-24 "$work/list" | grep -qxF "$name"; then
        rm -f "$file"
        gone=$((gone + 1))
    fi
done

cp "$work/list" "$LIST"
echo "$all sounds locked in mobile/ios/sounds ($fresh afresh, $gone files of others taken out)"
