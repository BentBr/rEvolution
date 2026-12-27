#!/usr/bin/env bash
# Renders the pictures Steam wants for achievements from the badges' vector sources
# (docs/design/svg/badges): 256 px, coloured and grey, on the game's dark ground, named
# after the achievement's name at the store (`game_app --achievement-table`).
# Runs in Docker: nothing has to be installed.
#
# Usage:
#   scripts/steam-icons.sh STORE_NAME=badge [STORE_NAME=badge ...]
#   scripts/steam-icons.sh MASTERED_THE_WALL=the_wall INVASIVE_SPECIES=invasive_species

set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$#" -eq 0 ]; then
    echo "usage: scripts/steam-icons.sh STORE_NAME=badge [...]" >&2
    exit 2
fi

# The grey is the picture's brightness (Rec. 601) at 71.5 %, as in the first set.
docker run --rm -i -v "$PWD:/w" alpine:3.21 sh -s -- "$@" <<'INNER'
set -eu
apk add --no-cache rsvg-convert imagemagick >/dev/null
out=/w/packaging/steam/achievements
for pair in "$@"; do
    name=${pair%%=*}
    badge=${pair#*=}
    rsvg-convert -w 256 -h 256 "/w/docs/design/svg/badges/$badge.svg" -o /tmp/badge.png
    magick /tmp/badge.png -background 'srgb(11,34,41)' -flatten -alpha off -strip \
        "PNG24:$out/${name}_ACHIEVED.png"
    magick "$out/${name}_ACHIEVED.png" \
        -color-matrix '0.2138 0.4197 0.0815 0.2138 0.4197 0.0815 0.2138 0.4197 0.0815' \
        -strip "PNG24:$out/${name}_UNACHIEVED.png"
    echo "rendered $name"
done
INNER
