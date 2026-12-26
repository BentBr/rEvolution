#!/usr/bin/env bash
# Keeps source files small enough to read in one sitting.
#   Rust source: soft 300 / hard 500 lines, the trailing `#[cfg(test)] mod tests`
#   block excluded. Integration test files (tests/): hard 500 lines.

set -euo pipefail
cd "$(dirname "$0")/.."

SOFT=300
HARD=500
EXIT=0

while IFS= read -r f; do
  if [[ "$f" == */tests/* ]]; then
    lines=$(wc -l < "$f")
    if (( lines > HARD )); then
      echo "ERROR: $f has $lines lines (hard limit $HARD for test files)" >&2
      EXIT=1
    fi
    continue
  fi
  # Strip the test module: from the `#[cfg(test)]` that stands right above `mod tests`
  # to the end of the file. Any other `#[cfg(test)]` (a test-only `mod` or `use` further
  # up) is a line like every other, and what follows it counts.
  lines=$(awk 'marker && /^mod tests/ {print NR - 2; found = 1; exit}
               {marker = /^#\[cfg\(test\)\]/}
               END {if (!found) print NR}' "$f")
  if (( lines > HARD )); then
    echo "ERROR: $f has $lines lines (hard limit $HARD)" >&2
    EXIT=1
  elif (( lines > SOFT )); then
    echo "WARN: $f has $lines lines (soft limit $SOFT)"
  fi
done < <(find crates -type f -name "*.rs" -not -path "*/target/*")

exit $EXIT
