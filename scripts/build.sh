#!/bin/sh
# Builds the app in Docker: scripts/build.sh [linux] [windows] [android]
# Without a name it builds all three. The files are in target/docker.
# The Android app gets your own key if src-tauri/gen/android/keystore.properties names it.
set -eu
cd "$(dirname "$0")/.."

key="$HOME/.android/debug.keystore"
own=src-tauri/gen/android/keystore.properties
[ $# -gt 0 ] || set -- linux windows android
for system; do
  case $system in
    linux | windows | android) ;;
    *) echo "Unknown system: $system. Choose linux, windows or android." >&2 && exit 1 ;;
  esac
done
for system; do
  set -- --target "$system" --output "target/docker/$system"
  if [ "$system" = android ] && [ -f "$own" ]; then
    # In the container the key is somewhere else.
    store=$(sed -n 's/^storeFile=//p' "$own")
    [ -f "$store" ] || { echo "No key at $store, which $own names." >&2 && exit 1; }
    inside=$(mktemp)
    trap 'rm -f "$inside"' EXIT
    sed 's|^storeFile=.*|storeFile=/run/secrets/release.jks|' "$own" > "$inside"
    set -- "$@" --secret "id=release-key,src=$store" --secret "id=release-properties,src=$inside"
  elif [ "$system" = android ] && [ -f "$key" ]; then
    set -- "$@" --secret "id=key,src=$key"
  fi
  docker buildx build "$@" .
done
ls -lh target/docker/*
