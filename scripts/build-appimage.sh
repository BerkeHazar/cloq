#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
if [ -z "$version" ]; then
    echo "Cargo.toml icinde surum bulunamadi" >&2
    exit 1
fi

cargo build --release --locked

appdir="$root/target/appimage/AppDir"
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin"
install -m 0755 target/release/cloq "$appdir/usr/bin/cloq"
install -m 0755 packaging/AppRun "$appdir/AppRun"
install -m 0644 packaging/cloq.desktop "$appdir/cloq.desktop"
install -m 0644 assets/icon.png "$appdir/cloq.png"

tool="$root/target/appimage/appimagetool-x86_64.AppImage"
if [ ! -x "$tool" ]; then
    mkdir -p "$(dirname "$tool")"
    curl -L --fail --silent --show-error \
        -o "$tool" \
        https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
    chmod +x "$tool"
fi

mkdir -p dist
export APPIMAGE_EXTRACT_AND_RUN=1
ARCH=x86_64 "$tool" --no-appstream "$appdir" "$root/dist/Cloq-$version-x86_64.AppImage"

echo "hazir: dist/Cloq-$version-x86_64.AppImage"
