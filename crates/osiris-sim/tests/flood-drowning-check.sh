#!/bin/sh
# The acceptance checks for a walker caught by the Nile flood (GUL-2318, flood bug B).
#
#   sh crates/osiris-sim/tests/flood-drowning-check.sh AC-1
#   sh crates/osiris-sim/tests/flood-drowning-check.sh AC-2
#
# AC-1 is the walker under the water alone. AC-2 is the whole `flood_drowning.rs`, which
# also holds the walker on dry land, the one on a ferry lane, and the one whose drowning
# takes a person out of the population. The tests build their own river, floodplain,
# roads and walkers, so no game data is needed. The script prints the one line the
# factory reads, `AC-<n>: PASS` or `AC-<n>: FAIL <why>`, and exits 1 when the check
# failed.
set -u

ac=${1:-}
case "$ac" in
    AC-1 | AC-2) ;;
    *)
        echo "usage: $0 AC-1|AC-2" >&2
        exit 2
        ;;
esac

root=$(git rev-parse --show-toplevel)
if [ -z "$root" ]; then
    echo "$ac: FAIL not inside the checkout (git rev-parse --show-toplevel)" >&2
    exit 2
fi
cd "$root" || exit 2

log=$(mktemp)
if [ -z "$log" ]; then
    echo "$ac: FAIL no temporary file (mktemp)" >&2
    exit 2
fi
trap 'rm -f "$log"' EXIT INT TERM

if [ "$ac" = AC-1 ]; then
    cargo test --quiet -p osiris-sim --test flood_drowning a_walker_on_a_flooded_tile_drowns -- --nocapture --test-threads=1 >"$log" 2>&1
    status=$?
else
    cargo test --quiet -p osiris-sim --test flood_drowning -- --nocapture --test-threads=1 >"$log" 2>&1
    status=$?
fi

line=$(grep -m1 -o "$ac: FAIL .*" "$log" | cut -c1-300)
if [ "$status" -ne 0 ] || [ -n "$line" ]; then
    if [ -z "$line" ]; then
        line=$(grep -m1 "^error" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line=$(grep -m1 "panicked at" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line="$ac: FAIL cargo test -p osiris-sim --test flood_drowning failed; run it for the output"
    fi
    echo "$line"
    exit 1
fi
echo "$ac: PASS"
exit 0
