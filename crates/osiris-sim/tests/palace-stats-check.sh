#!/bin/sh
# The acceptance check for city-palace-tooltip: the sim answers with the city stats on
# every palace tile, and the app's tooltip reads the game's labels and places its box
# beside the mouse as the original does.
# Usage: sh crates/osiris-sim/tests/palace-stats-check.sh AC-1
set -u
cd "$(dirname "$0")/../../.." || { echo "AC-1: FAIL cannot reach the repository root"; exit 1; }

ac="${1:-}"
tmp=$(mktemp -d) || { echo "${ac:-AC-?}: FAIL no temporary folder for the test output"; exit 1; }
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ "$ac" = "AC-1" ]; then
  if cargo test -p osiris-sim --test palace_stats > "$tmp/out" 2>&1; then
    if grep -q "test result: ok. 2 passed" "$tmp/out"; then
      echo "AC-1: PASS"
      exit 0
    fi
    result=$(grep "test result:" "$tmp/out" | tail -n 1 | cut -c1-200)
    echo "AC-1: FAIL expected 'test result: ok. 2 passed', got '${result:-no test result line}'"
    exit 1
  fi
  reason=$(grep -m 1 "^error" "$tmp/out" | cut -c1-200)
  [ -n "$reason" ] || reason=$(grep -m 1 "panicked at" "$tmp/out" | cut -c1-200)
  [ -n "$reason" ] || reason=$(tail -n 1 "$tmp/out" | cut -c1-200)
  echo "AC-1: FAIL cargo test failed: ${reason:-no output}"
  exit 1
fi

if [ "$ac" = "AC-2" ]; then
  if cargo test -p osiris-app --bin osiris palace_tooltip:: > "$tmp/out" 2>&1; then
    if grep -q "test result: ok. 4 passed" "$tmp/out"; then
      echo "AC-2: PASS"
      exit 0
    fi
    result=$(grep "test result:" "$tmp/out" | tail -n 1 | cut -c1-200)
    echo "AC-2: FAIL expected 'test result: ok. 4 passed', got '${result:-no test result line}'"
    exit 1
  fi
  reason=$(grep -m 1 "^error" "$tmp/out" | cut -c1-200)
  [ -n "$reason" ] || reason=$(grep -m 1 "panicked at" "$tmp/out" | cut -c1-200)
  [ -n "$reason" ] || reason=$(tail -n 1 "$tmp/out" | cut -c1-200)
  echo "AC-2: FAIL cargo test failed: ${reason:-no output}"
  exit 1
fi

echo "${ac:-AC-?}: FAIL unknown AC (expected AC-1 or AC-2)"
exit 2
