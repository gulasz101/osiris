#!/bin/sh
# The acceptance check for sim-beautification-marks (GUL-2779): a plaza goes only on a
# paved road and is a road mark, a dragged plaza marks and charges only paved road
# tiles, gardens are ground marks that draw as one 2x2 or 3x3 garden, old garden
# buildings become marks on load, and clearing removes both marks.
#
#   sh crates/osiris-sim/tests/beautification-marks-check.sh AC-1
#
# The tests build their own 40x40 world, roads and marks, so no game data is needed and
# the check gives the same result on the Mac and in CI. The script prints the one line
# the factory reads, `AC-<n>: PASS` or `AC-<n>: FAIL <why>`, and exits 1 when the check
# failed.
set -u

ac=${1:-}
if [ "$ac" != "AC-1" ]; then
    echo "${ac:-AC-?}: FAIL unknown acceptance criterion (the only one is AC-1)"
    exit 1
fi

root=$(git rev-parse --show-toplevel) || {
    echo "AC-1: FAIL cannot reach the repository root (git rev-parse --show-toplevel)"
    exit 1
}
cd "$root" || {
    echo "AC-1: FAIL cannot enter the repository root"
    exit 1
}

log=$(mktemp) || {
    echo "AC-1: FAIL no temporary file (mktemp)"
    exit 1
}
trap 'rm -f "$log"' EXIT INT TERM

cargo test --quiet -p osiris-sim --test beautification_marks -- --nocapture --test-threads=1 >"$log" 2>&1
status=$?

if [ "$status" -eq 0 ]; then
    echo "AC-1: PASS"
    exit 0
fi

line=$(grep -m1 "^AC-1: FAIL " "$log")
if [ -z "$line" ]; then
    line=$(grep -m1 "^error" "$log" | cut -c1-200)
fi
if [ -z "$line" ]; then
    line=$(grep -m1 "panicked at" "$log" | cut -c1-200)
fi
if [ -z "$line" ]; then
    line="AC-1: FAIL cargo test -p osiris-sim --test beautification_marks failed; run it for the output"
fi
echo "$line"
exit 1
