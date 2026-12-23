#!/usr/bin/env bash
# Builds the game for macOS and wraps it into an application bundle with its icon:
# target/bundle/rEvolution.app. `cargo run` has no bundle and shows the default icon.
#
# Usage:
#   scripts/bundle-macos.sh

set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$(uname -s)" != "Darwin" ]; then
    echo "bundle-macos.sh builds a macOS application and has to run on macOS" >&2
    exit 1
fi

# The one version of the workspace, as release-please keeps it in Cargo.toml.
version="$(sed -n 's/^version = "\(.*\)" # x-release-please-version$/\1/p' Cargo.toml)"
if [ -z "$version" ]; then
    echo "no workspace version found in Cargo.toml" >&2
    exit 1
fi

cargo build --release -p game_app

app="target/bundle/rEvolution.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/game_app "$app/Contents/MacOS/rEvolution"
cp packaging/icon/revolution.icns "$app/Contents/Resources/revolution.icns"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

echo "built $app (version $version)"
