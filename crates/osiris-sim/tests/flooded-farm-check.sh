#!/bin/sh
# The acceptance check for the drawings of a flooded floodplain farm (GUL-2715).
#
#   sh crates/osiris-sim/tests/flooded-farm-check.sh AC-1
#
# AC-1 is the whole `flooded_farm.rs`: the crops before the flood, no crops and no
# farmer while the water is on the farm, and the crops back after the water has gone.
# The test builds its own river, floodplain and farm, so no game data is needed. The
# script prints the one line the factory reads, `AC-1: PASS` or `AC-1: FAIL <why>`, and
# exits 1 when the check failed.
set -u

ac=${1:-}
case "$ac" in
    AC-1) ;;
    *)
        echo "usage: $0 AC-1" >&2
        exit 2
        ;;
esac

cd "$(dirname "$0")/../../.." || exit 2

log=$(mktemp)
if [ -z "$log" ]; then
    echo "$ac: FAIL no temporary file (mktemp)" >&2
    exit 2
fi
trap 'rm -f "$log"' EXIT INT TERM

cargo test -p osiris-sim --test flooded_farm -- --nocapture --test-threads=1 >"$log" 2>&1
status=$?

passed=$(grep -c "test result: ok. 3 passed" "$log")
line=$(sed -n "s/.*\($ac: FAIL .*\)/\1/p" "$log" | head -n 1)
if [ "$status" -eq 0 ] && [ "$passed" -ge 1 ]; then
    echo "$ac: PASS"
    exit 0
fi
if [ -z "$line" ]; then
    line=$(grep -m1 "^error" "$log" | cut -c1-200)
fi
if [ -z "$line" ]; then
    line=$(grep -m1 "panicked at" "$log" | cut -c1-200)
fi
if [ -z "$line" ]; then
    line="$ac: FAIL cargo test -p osiris-sim --test flooded_farm failed; run it for the output"
fi
echo "$line"
exit 1
