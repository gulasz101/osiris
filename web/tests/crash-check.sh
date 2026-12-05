#!/bin/sh
# The crash report check for one acceptance criterion of web-crash-report.
# Usage: sh web/tests/crash-check.sh AC-1
#
# AC-1: web/crash.js keeps the last 500 log lines, a 2-second heartbeat with the game
# state and a crash record in localStorage; on the next load an unclean exit or a panic
# gives a downloadable report and a clean exit gives none.
set -u
cd "$(dirname "$0")/../.." || exit 1

ac=${1:-AC-1}
if [ "$ac" != "AC-1" ]; then
    echo "crash-check: unknown acceptance criterion '$ac'"
    exit 2
fi

out=$(node web/tests/crash-test.mjs 2>&1)
status=$?
printf '%s\n' "$out"

if [ "$status" -eq 0 ]; then
    echo "AC-1: PASS"
    exit 0
fi

reason=$(printf '%s\n' "$out" | awk '/^FAIL: / { sub(/^FAIL: /, ""); print; exit }')
if [ -z "$reason" ]; then
    case "$out" in
        *"Cannot find module"*) reason="web/crash.js is missing";;
        *) reason="web/tests/crash-test.mjs did not run";;
    esac
fi
echo "AC-1: FAIL $reason"
exit 1
