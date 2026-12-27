#!/usr/bin/env bash
# Builds the game for Steam and lays out what Steam is given: the executable and, beside
# it, Valve's library - without which the Steam build does not start.
#
#   macOS    target/steam/rEvolution.app   (the library in Contents/MacOS)
#   Windows  target/steam/rEvolution.exe + steam_api64.dll   (run in Git Bash)
#   Linux    target/steam/rEvolution + libsteam_api.so
#
# Usage:
#   scripts/package-steam.sh

set -euo pipefail
cd "$(dirname "$0")/.."

case "$(uname -s)" in
    Darwin) library="libsteam_api.dylib" ;;
    Linux) library="libsteam_api.so" ;;
    MINGW* | MSYS* | CYGWIN*) library="steam_api64.dll" ;;
    *)
        echo "package-steam.sh does not know this system: $(uname -s)" >&2
        exit 1
        ;;
esac

cargo build --release -p game_app --features steam

# The build of the Steam crate leaves the library in its own folder; earlier builds may
# have left others, so the newest counts.
found=""
while IFS= read -r candidate; do
    if [ -z "$found" ] || [ "$candidate" -nt "$found" ]; then
        found="$candidate"
    fi
done < <(find target/release/build -type f -name "$library" -path "*steamworks-sys*")
if [ -z "$found" ]; then
    echo "no $library under target/release/build: did the Steam crate build?" >&2
    exit 1
fi

out="target/steam"
rm -rf "$out"
mkdir -p "$out"

case "$library" in
    libsteam_api.dylib)
        version="$(sed -n 's/^version = "\(.*\)" # x-release-please-version$/\1/p' Cargo.toml)"
        if [ -z "$version" ]; then
            echo "no workspace version found in Cargo.toml" >&2
            exit 1
        fi
        app="$out/rEvolution.app"
        mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
        cp target/release/game_app "$app/Contents/MacOS/rEvolution"
        cp "$found" "$app/Contents/MacOS/$library"
        cp packaging/icon/revolution.icns "$app/Contents/Resources/revolution.icns"
        sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
        plutil -lint "$app/Contents/Info.plist"
        ;;
    steam_api64.dll)
        cp target/release/game_app.exe "$out/rEvolution.exe"
        cp "$found" "$out/$library"
        ;;
    *)
        cp target/release/game_app "$out/rEvolution"
        cp "$found" "$out/$library"
        ;;
esac

echo "built $out for Steam, with $library from $found"
