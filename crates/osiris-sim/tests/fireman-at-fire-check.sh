#!/bin/sh
# The acceptance check for fire bug C (change `sim-fireman-at-fire`): a fireman who
# reaches a fire stands at it, faces it and sprays it before it goes out, the splash
# plays when he starts and nothing at the rubble, and the earlier fire fighting still
# holds.
#
#   sh crates/osiris-sim/tests/fireman-at-fire-check.sh AC-1
#
# It runs `fireman_at_fire` (4 tests) and then the earlier `fire_fighting` (3 tests)
# and prints the one line the factory reads, `AC-1: PASS` or `AC-1: FAIL <why>`,
# exiting 1 when the check failed. In red the new tests do not compile, which is a
# FAIL. The tests build their own city: no game data is needed.
set -u

ac=${1:-}
if [ "$ac" != "AC-1" ]; then
    echo "${ac:-AC-?}: FAIL unknown acceptance criterion (the only one is AC-1)"
    exit 1
fi

cd "$(dirname "$0")/../../.." || { echo "AC-1: FAIL cannot reach the repository root"; exit 1; }

tmp=$(mktemp -d) || { echo "AC-1: FAIL no temporary folder for the test output"; exit 1; }
trap 'rm -rf "$tmp"' EXIT INT TERM

if cargo test -p osiris-sim --test fireman_at_fire > "$tmp/new" 2>&1; then
    if grep -q "test result: ok. 4 passed" "$tmp/new"; then
        if cargo test -p osiris-sim --test fire_fighting > "$tmp/old" 2>&1; then
            if grep -q "test result: ok. 3 passed" "$tmp/old"; then
                echo "AC-1: PASS"
                exit 0
            fi
            line=$(grep "test result:" "$tmp/old" | tail -n 1 | cut -c1-200)
            echo "AC-1: FAIL the earlier fire fighting tests: expected 'test result: ok. 3 passed', got '${line:-no test result line}'"
            exit 1
        fi
        reason=$(grep -m 1 "^error" "$tmp/old" | cut -c1-200)
        [ -n "$reason" ] || reason=$(grep -m 1 "panicked at" "$tmp/old" | cut -c1-200)
        [ -n "$reason" ] || reason=$(tail -n 1 "$tmp/old" | cut -c1-200)
        echo "AC-1: FAIL the earlier fire fighting tests: ${reason:-cargo test failed with no output}"
        exit 1
    fi
    line=$(grep "test result:" "$tmp/new" | tail -n 1 | cut -c1-200)
    echo "AC-1: FAIL expected 'test result: ok. 4 passed' from fireman_at_fire, got '${line:-no test result line}'"
    exit 1
fi

reason=$(grep -m 1 "^error" "$tmp/new" | cut -c1-200)
[ -n "$reason" ] || reason=$(grep -m 1 "panicked at" "$tmp/new" | cut -c1-200)
[ -n "$reason" ] || reason=$(tail -n 1 "$tmp/new" | cut -c1-200)
echo "AC-1: FAIL fireman_at_fire: ${reason:-cargo test failed with no output}"
exit 1
