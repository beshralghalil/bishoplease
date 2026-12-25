#!/bin/sh
# Installs Stockfish 19 for development.
#   scripts/stockfish.sh           this computer
#   scripts/stockfish.sh android   into the Android app
set -eu
cd "$(dirname "$0")/.."

case "${1-desktop}" in
desktop)
  name=stockfish-linux-x86-64-universal
  sha256=9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f
  target="${XDG_DATA_HOME:-$HOME/.local/share}/app.enpassant/engines/stockfish"
  ;;
android)
  name=stockfish-android-arm64-universal
  sha256=ebb24051aa4a222b4daaf049b882ecf1163d370c128fe02316602643f4d5e426
  # Android only runs programs named like a library.
  target=src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/libstockfish.so
  ;;
*)
  echo "usage: $0 [desktop|android]" >&2
  exit 1
  ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fL -sS -o "$work/sf.tar.gz" \
  "https://github.com/official-stockfish/Stockfish/releases/download/sf_19/$name.tar.gz"
echo "$sha256  $work/sf.tar.gz" | sha256sum -c --quiet
tar xzf "$work/sf.tar.gz" -C "$work" "stockfish/$name"
mkdir -p "$(dirname "$target")"
install -m 755 "$work/stockfish/$name" "$target"
echo "Installed $target"
