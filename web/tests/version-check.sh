#!/bin/sh
# Check for the web-version work order. Usage: sh web/tests/version-check.sh AC-1
# Prints one line per AC and exits 1 when an AC does not pass.
set -u
cd "$(dirname "$0")/../.." || exit 1

ac="${1:-}"
if [ -z "$ac" ]; then
    echo "usage: sh web/tests/version-check.sh AC-1" >&2
    exit 1
fi

case "$ac" in
AC-1)
    out=$(node web/tests/version-test.mjs 2>&1)
    status=$?
    if [ "$status" -eq 0 ]; then
        if printf '%s\n' "$out" | grep -q "version test: OK"; then
            echo "AC-1: PASS"
            exit 0
        fi
    fi
    reason=""
    if printf '%s\n' "$out" | grep -q "FAIL"; then
        reason=$(printf '%s\n' "$out" | grep -m1 "FAIL")
        reason=${reason#FAIL: }
    else
        reason=$(printf '%s\n' "$out" | grep -v '^$' | tail -n 1)
    fi
    if [ -z "$reason" ]; then
        reason="node exited $status without a reason"
    fi
    echo "AC-1: FAIL $reason"
    exit 1
    ;;
*)
    echo "$ac: FAIL unknown acceptance criterion"
    exit 1
    ;;
esac
