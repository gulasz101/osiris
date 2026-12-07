#!/bin/sh
# The check for the web-next-mission work order (GUL-2908; this stage GUL-2929: the next
# city starts its music without freezing the page).
#
# Usage: sh web/tests/next-mission-check.sh AC-1
#
# AC-1: with sound on, a family wins its cities up to city 4, each new city's music starts,
# the page answers within 5 s through every transition, and city 4 turns a month.
#
# One check, one line, exit 0 for PASS and 1 for FAIL: the factory protocol allows nothing
# else, so a machine that cannot give a verdict gets a FAIL that says what it is missing
# rather than a third exit code. It is never a PASS it did not earn.
#
# The run is `SMOKE_NEXT=1 node smoke.mjs` in web/tests (the SMOKE_NEXT section of
# web/tests/smoke.mjs): it walks a new family's history through four won missions, keeps a
# 5 s watchdog on the page the whole way, requires a `osiris web: music <file>` line from
# every city it starts with the page's AudioContext running, and turns a month in city 4.
set -u
cd "$(dirname "$0")/../.." || exit 1

ac="${1:-AC-1}"
if [ "$ac" != "AC-1" ]; then
    echo "$ac: FAIL unknown acceptance criterion"
    exit 1
fi

# The run reads a real Pharaoh install (no game file is in the repo, AGENTS.md) and drives a
# real browser, so it only means something on a machine with both. `OSIRIS_DATA` names the
# install; the folder below is the one this repo's own design files use for the smoke runs
# (openspec/changes/archive/2026-11-17-web-movies/design.md), so a factory run on the Air
# finds the files without the environment set. The path is never compared or printed as a
# result: without either folder the check FAILs and names what is missing.
data="${OSIRIS_DATA:-}"
if [ -z "$data" ] || [ ! -d "$data" ]; then
    data=/Users/paperclip/PharaohData/Akhenaten/resources
fi
if [ ! -d "$data" ]; then
    echo "AC-1: FAIL the run needs the game files: set OSIRIS_DATA to a Pharaoh resources folder (no install at ${OSIRIS_DATA:-<unset>} or at the folder the design files use)"
    exit 1
fi
OSIRIS_DATA="$data"
export OSIRIS_DATA

# The browser build and the test's own packages first, so the limit below is spent on the
# family history alone and a build failure says so instead of looking like a lost city.
if ! build=$(sh scripts/build-web.sh 2>&1); then
    printf '%s\n' "$build" | tail -n 20
    echo "AC-1: FAIL the browser build failed"
    exit 1
fi
if ! packages=$(cd web/tests && npm install --silent 2>&1); then
    printf '%s\n' "$packages" | tail -n 20
    echo "AC-1: FAIL npm install in web/tests failed"
    exit 1
fi

# Five cities, each keeping the new city's briefing up for 15 s, and each step allowed 300 s
# before the run itself gives up, so the walk gets its own limit rather than the smoke
# script's game-data one. `timeout` is on the Air and on the CI image; without it the run
# still has its own per-step deadlines, so it only loses the outer limit.
limit=${SMOKE_TIMEOUT:-1800}
if [ -n "$(command -v timeout 2>&1)" ]; then
    log=$(cd web/tests && SMOKE_NEXT=1 timeout "$limit" node smoke.mjs 2>&1)
else
    log=$(cd web/tests && SMOKE_NEXT=1 node smoke.mjs 2>&1)
fi
status=$?

if printf '%s\n' "$log" | grep -q "osiris web: next mission OK"; then
    printf '%s\n' "$log" | grep -E "^osiris web: (city [0-9]+ (music|turned month)|next mission OK)" | tail -n 20
    echo "AC-1: PASS"
    exit 0
fi

# The whole tail, and before the verdict: a run that died on its own (a throw, a crashed
# renderer, a frozen page) says why in these lines, and a filtered log drops exactly the
# reason it died.
printf '%s\n' "$log" | tail -n 40

reason=$(printf '%s\n' "$log" | grep -m 1 -E "^(FAIL|FATAL): ")
if [ -n "$reason" ]; then
    reason=${reason#FAIL: }
    reason=${reason#FATAL: }
elif [ "$status" -eq 124 ]; then
    reason="the run was killed by its ${limit} s timeout before city 4 turned a month"
else
    reason="the run printed no 'osiris web: next mission OK' (exit $status)"
fi
echo "AC-1: FAIL $reason"
exit 1
