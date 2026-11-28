#!/bin/sh
# The acceptance checks for the Nile flood over floodplain farms (GUL-2317).
#
#   sh crates/osiris-sim/tests/flood-farms-check.sh AC-1
#   sh crates/osiris-sim/tests/flood-farms-check.sh AC-2
#
# AC-1 is the farm under the water alone. AC-2 is the whole `flood_farms.rs`, which also
# holds the farmer who reaches the flooded farm and the farm coming back after the water
# has gone. The tests build their own river, floodplain and farm, so no game data is
# needed. The script prints the one line the factory reads, `AC-<n>: PASS` or
# `AC-<n>: FAIL <why>`, and exits 1 when the check failed.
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
    cargo test --quiet -p osiris-sim --test flood_farms flood_covers_a_floodplain_farm -- --nocapture --test-threads=1 >"$log" 2>&1
    status=$?
else
    cargo test --quiet -p osiris-sim --test flood_farms -- --nocapture --test-threads=1 >"$log" 2>&1
    status=$?
fi

line=$(grep -m1 "^$ac: FAIL " "$log")
if [ "$status" -ne 0 ] || [ -n "$line" ]; then
    if [ -z "$line" ]; then
        line=$(grep -m1 "^error" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line=$(grep -m1 "panicked at" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line="$ac: FAIL cargo test -p osiris-sim --test flood_farms failed; run it for the output"
    fi
    echo "$line"
    exit 1
fi
echo "$ac: PASS"
exit 0
