#!/bin/sh
# The name of this build, printed on stdout and written into web/version.js for the page.
#
# The name is the newest release tag, `vYYYY.MM.N`, plus how far past it the checkout is:
# `v2026.12.1`, or `v2026.12.1-3-gabc1234` three commits after it. Our own releases use
# that tag shape, so the upstream engine tags `v0.1.x` are skipped on purpose. A checkout
# with no release tag yet (a fresh clone of main, or CI with `fetch-depth: 1`) is named
# after the Cargo version and the commit instead: `0.1.17+abc1234`.
set -eu
cd "$(dirname "$0")/.." || exit 1

version=$(git describe --tags --match 'v20*' 2>/dev/null || true)
if [ -z "$version" ]; then
    sha=$(git rev-parse --short=7 HEAD 2>/dev/null || echo "0000000")
    cargo_version=$(awk -F'"' '
        /^\[workspace\.package\]/ { in_section = 1; next }
        /^\[/ { in_section = 0 }
        in_section && /^version *=/ { print $2; exit }
    ' Cargo.toml)
    if [ -z "$cargo_version" ]; then
        cargo_version="0.0.0"
    fi
    version="${cargo_version}+${sha}"
fi

printf 'globalThis.osirisVersion = "%s";\n' "$version" > web/version.js
printf '%s\n' "$version"
