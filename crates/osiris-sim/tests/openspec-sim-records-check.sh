#!/bin/sh
# The OpenSpec records for the three sim fixes (GUL-2817, parent GUL-2712).
#
#   sh crates/osiris-sim/tests/openspec-sim-records-check.sh AC-1
#
# AC-1: the drowning walker, the flooded farm that draws its crops and farmer, and the
# fireman who walks to the fire were all fixed in code before this work order. What was
# missing is the paperwork: an archived change for each fix, and the live capability it
# leaves behind in `openspec/specs/`. The check reads the records on disk instead of the
# code, and finishes with `scripts/openspec validate --all --strict`, so a record that
# does not parse as an OpenSpec spec fails here as well.
#
# Nothing machine-specific is read: paths come from `git rev-parse --show-toplevel` and
# the temporary folder from `mktemp -d`, so the check says the same thing on the M1 Air
# and in GitHub CI. It prints the one line the factory reads, `AC-1: PASS` or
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
    echo "$ac: FAIL not inside the checkout (git rev-parse --show-toplevel)"
    exit 2
fi
cd "$root" || exit 2

work=$(mktemp -d)
if [ -z "$work" ] || [ ! -d "$work" ]; then
    echo "$ac: FAIL no temporary folder (mktemp -d)"
    exit 2
fi
trap 'rm -rf "$work"' EXIT INT TERM

fail() {
    echo "$ac: FAIL $1"
    exit 1
}

# The live capabilities this work order has to leave behind, and the number of
# requirements each one must carry.
capabilities='sim-flood-drowning sim-flooded-farm-draw sim-fire-fighting'

# --- one archived change per fix -------------------------------------------------
for cap in $capabilities; do
    archived=
    count=0
    for dir in openspec/changes/archive/*/; do
        [ -d "$dir" ] || continue
        name=${dir%/}
        name=${name##*/}
        case "$name" in
            [0-9]*-"$cap")
                archived=$name
                count=$((count + 1))
                ;;
        esac
    done

    if [ "$count" -eq 0 ]; then
        fail "no archived change for $cap: expected openspec/changes/archive/<date>-$cap/"
    fi
    if [ "$count" -gt 1 ]; then
        fail "$cap has $count archived changes, expected one: $archived"
    fi

    change="openspec/changes/archive/$archived"

    if [ ! -s "$change/proposal.md" ]; then
        fail "$archived has no proposal.md with text in it"
    fi
    if [ ! -s "$change/tasks.md" ]; then
        fail "$archived has no tasks.md with text in it"
    fi
    if [ ! -s "$change/specs/$cap/spec.md" ]; then
        fail "$archived has no delta spec at specs/$cap/spec.md"
    fi
    if ! grep -q '^### Requirement: ' "$change/specs/$cap/spec.md"; then
        fail "$archived/specs/$cap/spec.md has no '### Requirement:' in it"
    fi

    open=$(grep -m1 '^- \[ \]' "$change/tasks.md")
    if [ -n "$open" ]; then
        fail "$archived still has an open task: $(echo "$open" | cut -c1-160)"
    fi
    if ! grep -q '^- \[x\]' "$change/tasks.md"; then
        fail "$archived/tasks.md has no ticked task, so nothing says the fix was done"
    fi

    # An archived change is gone from the queue; a copy left in `openspec/changes/`
    # makes the same work look both done and still open.
    if [ -d "openspec/changes/$cap" ]; then
        fail "openspec/changes/$cap is still waiting while $archived is archived"
    fi
done

# --- one live capability per fix --------------------------------------------------
for cap in $capabilities; do
    spec="openspec/specs/$cap/spec.md"
    if [ ! -s "$spec" ]; then
        fail "no live capability: expected $spec"
    fi

    if ! grep -q '^## Purpose' "$spec"; then
        fail "$spec has no '## Purpose' section"
    fi

    # A real Purpose, not a placeholder: the prose between `## Purpose` and the next
    # `## ` heading has to be a paragraph of its own.
    awk '/^## Purpose/ { inside = 1; next } /^## / { inside = 0 } inside' "$spec" >"$work/purpose.txt"
    words=$(wc -w <"$work/purpose.txt" | tr -d ' ')
    if [ "$words" -lt 20 ]; then
        fail "$spec has a $words-word Purpose, expected at least 20 words"
    fi
    if grep -qiE '^(todo|tbd|fixme)\b|placeholder' "$work/purpose.txt"; then
        fail "$spec has a placeholder Purpose: $(grep -m1 -iE 'todo|tbd|fixme|placeholder' "$work/purpose.txt" | cut -c1-160)"
    fi

    if ! grep -q '^## Requirements' "$spec"; then
        fail "$spec has no '## Requirements' section"
    fi
    requirements=$(grep -c '^### Requirement: ' "$spec")
    if [ "$requirements" -eq 0 ]; then
        fail "$spec has no '### Requirement:' in it"
    fi

    # The fireman fix carries two behaviours: the fireman walks to the fire, and a
    # fire out of reach keeps burning.
    if [ "$cap" = sim-fire-fighting ] && [ "$requirements" -ne 2 ]; then
        fail "$spec has $requirements requirements, expected 2"
    fi
done

# --- the whole of `openspec/` still parses ---------------------------------------
sh scripts/openspec validate --all --strict >"$work/validate.log" 2>&1
status=$?
if [ "$status" -ne 0 ]; then
    line=$(grep -m1 '✗' "$work/validate.log" | cut -c1-200)
    if [ -z "$line" ]; then
        line=$(grep -m1 -i 'error' "$work/validate.log" | cut -c1-200)
    fi
    if [ -z "$line" ]; then
        line=$(tail -1 "$work/validate.log" | cut -c1-200)
    fi
    fail "openspec validate --all --strict failed: $line"
fi

echo "$ac: PASS"
exit 0
