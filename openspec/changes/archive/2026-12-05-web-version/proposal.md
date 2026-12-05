# web-version: the page always shows which version runs

## Why
Wojtek, 2026-12-04 (GUL-2712, item 6): "add versioning to the main screen on game loading ...
so the game on the GitHub page always shows somewhere what version I'm running and has a link to
the changelog, so I can see what was recently fixed."

Every published build of the page is the same page: nothing on it says which build it is. The
Rust main menu draws `Osiris {CARGO_PKG_VERSION}` (`crates/osiris-app/src/menu.rs:1549`), which
is `0.1.17` for every build of our fork until the upstream engine bumps it, so it does not tell
one published build from another.

Our releases are git tags `vYYYY.MM.N` (`v2026.12.1`), chosen so they never clash with the
upstream engine tags `v0.1.x` we merge from `joemalott/osiris`. The GitHub releases page,
`https://github.com/gulasz101/osiris/releases`, lists them with notes generated from the merged
pull requests: that page is the changelog.

## What changes
- `scripts/web-version.sh` (new): name the build and write it into `web/version.js`.
- `scripts/build-web.sh`: stamp the name before the wasm build.
- `web/version-ui.js` (new): `showVersion(doc, version)` and `CHANGELOG_URL`.
- `web/index.html`: load `version.js` before `main.js`; show the name on the title screen, the
  loading screen and the in-game bar; link the changelog from the title screen's credits.
- `web/main.js`: call `showVersion` once on start.
- `scripts/check.sh`: run `web/tests/version-test.mjs`.
- `.gitignore`: `web/version.js` is generated, not committed.
- `docs/STATUS.md`: one line saying where the version shows.

## What does not change
- Game rules and graphics. No Rust code.
- The version line inside the Rust main menu.
- The GitHub workflows, the release workflow and the tags themselves (a separate Ops issue,
  because `.github/` is a never-path).
- No `CHANGELOG.md` file: the releases page is the changelog.
