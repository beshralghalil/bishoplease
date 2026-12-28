#!/bin/sh
# Makes a Flatpak from the Debian package: scripts/flatpak.sh <package.deb> <file.flatpak>
# Only the packing tools of Flatpak are used, because flatpak-builder cannot run in Docker.
set -eu

# Flatpak wants a longer name than app.bishoplease.
id=io.github.beshralghalil.bishoplease
runtime=x86_64/51

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
dpkg-deb -x "$1" "$work/deb"
mkdir -p "$work/app"
mv "$work/deb/usr" "$work/app/files"
cat > "$work/app/metadata" <<EOF
[Application]
name=$id
runtime=org.gnome.Platform/$runtime
sdk=org.gnome.Sdk/$runtime
command=bishoplease
EOF
# Only files named like the app are shown to the system.
find "$work/app/files/share" -type f -name 'bishoplease.*' | while read -r file; do
  mv "$file" "$(dirname "$file")/$id.${file##*.}"
done
sed -i "s/^Icon=.*/Icon=$id/" "$work/app/files/share/applications/$id.desktop"

# Saved games are in that folder of the documents. Without it they would be lost on closing.
flatpak build-finish "$work/app" --share=network --share=ipc \
  --socket=wayland --socket=fallback-x11 --socket=pulseaudio --device=dri \
  --filesystem="xdg-documents/Bishop, Please:create"
flatpak build-export --disable-sandbox "$work/repo" "$work/app"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  "$work/repo" "$2" "$id"
