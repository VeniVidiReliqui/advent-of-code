#!/usr/bin/env bash
# Scaffold a new day: src/bin/dayNN.rs from templates/day.rs plus an empty
# inputs/dayNN.txt to paste your puzzle input into.
#
# Usage: scripts/new-day.sh <day-number>
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]{1,2}$ ]]; then
    echo "usage: $0 <day-number 1-25>" >&2
    exit 1
fi

day=$((10#$1))
if (( day < 1 || day > 25 )); then
    echo "day must be between 1 and 25" >&2
    exit 1
fi

padded=$(printf '%02d' "$day")
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="$root/src/bin/day$padded.rs"
input="$root/inputs/day$padded.txt"

if [[ -e "$bin" ]]; then
    echo "$bin already exists; not overwriting" >&2
    exit 1
fi

sed "s/{{DAY}}/$day/g" "$root/templates/day.rs" > "$bin"
touch "$input"

echo "created src/bin/day$padded.rs"
echo "created inputs/day$padded.txt  (paste your puzzle input here)"
echo "run with: cargo run --release --bin day$padded"
