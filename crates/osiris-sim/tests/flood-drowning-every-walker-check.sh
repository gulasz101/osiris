#!/bin/sh
# The acceptance checks for a cart pusher caught by the Nile flood (GUL-2714, flood bug A).
#
#   sh crates/osiris-sim/tests/flood-drowning-every-walker-check.sh AC-1
#
# AC-1 is the whole `flood_drowning_every_walker.rs`: a cart pusher the flood catches
# drowns within two game days, and a cart pusher on dry land or on a ferry crossing
# lives. The tests build their own river, floodplain, road and ferry crossing, so no
# game data is needed. The script prints the one line the factory reads, `AC-1: PASS` or
# `AC-1: FAIL <why>`, and exits 1 when the check failed.
set -u

ac=${1:-}
case "$ac" in
    AC-1) ;;
    *)
        echo "usage: $0 AC-1" >&2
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

cargo test --quiet -p osiris-sim --test flood_drowning_every_walker -- --nocapture --test-threads=1 >"$log" 2>&1
status=$?

line=$(grep -m1 -o "$ac: FAIL .*" "$log" | cut -c1-300)
if [ "$status" -ne 0 ] || [ -n "$line" ]; then
    if [ -z "$line" ]; then
        line=$(grep -m1 "^error" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line=$(grep -m1 "panicked at" "$log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line="$ac: FAIL cargo test -p osiris-sim --test flood_drowning_every_walker failed; run it for the output"
    fi
    echo "$line"
    exit 1
fi
echo "$ac: PASS"
exit 0
