#!/bin/sh
# Builds the app in Docker: scripts/build.sh [linux] [windows] [android]
# Without a name it builds all three. The files are in target/docker.
set -eu
cd "$(dirname "$0")/.."

key="$HOME/.android/debug.keystore"
[ $# -gt 0 ] || set -- linux windows android
for system; do
  case $system in
    linux | windows | android) ;;
    *) echo "Unknown system: $system. Choose linux, windows or android." >&2 && exit 1 ;;
  esac
done
for system; do
  secret=
  if [ "$system" = android ] && [ -f "$key" ]; then secret="id=key,src=$key"; fi
  docker buildx build ${secret:+--secret "$secret"} --target "$system" --output "target/docker/$system" .
done
ls -lh target/docker/*
