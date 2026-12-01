#!/bin/sh
# The fire-fighting reach acceptance checks (change `sim-fire-fighting-reach`).
#
#   sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-1
#   sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-2
#   sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-3
#
# AC-1 is the ruin whose nearest road is two tiles away; AC-2 is the fireman walking
# home who stops for a fire he passes; AC-3 is the whole of both fire-fighting test
# files, the old GUL-2271 ones and these. The tests build their own city, so no game
# data is needed.
set -u

ac=${1:-}
case "$ac" in
    AC-1 | AC-2 | AC-3) ;;
    *)
        echo "usage: $0 AC-1|AC-2|AC-3" >&2
        exit 2
        ;;
esac

cd "$(dirname "$0")/../../.." || exit 2

case "$ac" in
    AC-1)
        name=fireman_reaches_a_ruin_two_tiles_from_the_road
        out=$(cargo test -p osiris-sim --test fire_fighting_reach -- --exact "$name" 2>&1)
        status=$?
        ;;
    AC-2)
        name=returning_fireman_goes_to_a_fire
        out=$(cargo test -p osiris-sim --test fire_fighting_reach -- --exact "$name" 2>&1)
        status=$?
        ;;
    AC-3)
        out=$(cargo test -p osiris-sim --test fire_fighting_reach --test fire_fighting 2>&1)
        status=$?
        ;;
esac

if [ "$ac" = AC-3 ]; then
    files=$(printf '%s\n' "$out" | grep -c '^test result: ok\. 3 passed')
    if [ "$status" -eq 0 ] && [ "$files" -eq 2 ]; then
        echo "AC-3: PASS"
        exit 0
    fi
    if [ "$status" -ne 0 ]; then
        echo "AC-3: FAIL cargo test --test fire_fighting_reach --test fire_fighting failed; run it for the output"
    else
        echo "AC-3: FAIL both test files must report \"test result: ok. 3 passed\", saw $files of 2"
    fi
    exit 1
fi

if [ "$status" -eq 0 ] && printf '%s\n' "$out" | grep -q '^test result: ok\. 1 passed'; then
    echo "$ac: PASS"
    exit 0
fi
if [ "$status" -ne 0 ]; then
    echo "$ac: FAIL $name failed; run: cargo test -p osiris-sim --test fire_fighting_reach -- --exact $name"
else
    echo "$ac: FAIL $name did not report \"test result: ok. 1 passed\""
fi
exit 1
