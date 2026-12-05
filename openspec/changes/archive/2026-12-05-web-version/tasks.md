# web-version: tasks

## 1. Name the build

- [x] 1.1 New `scripts/web-version.sh` (POSIX `sh`, `cd "$(dirname "$0")/.."` first): the name is
      `git describe --tags --match 'v20*'` when that succeeds, otherwise the workspace version
      from `Cargo.toml` and `git rev-parse --short=7 HEAD` joined with `+`. It prints the name on
      stdout and writes one line, `globalThis.osirisVersion = "<name>";`, into `web/version.js`.
      Check: `sh web/tests/version-check.sh AC-1` prints `AC-1: PASS`.
- [x] 1.2 `scripts/build-web.sh` runs `sh scripts/web-version.sh` once at the start, so every
      built page carries the name of the checkout it came from.
      Check: `bash -n scripts/build-web.sh` passes.
- [x] 1.3 `.gitignore`: add `web/version.js`, which is generated.
      Check: `git status --short` does not list `web/version.js`.

## 2. Show it on the page

- [x] 2.1 New `web/version-ui.js` exporting `showVersion(doc, version)` and
      `CHANGELOG_URL = "https://github.com/gulasz101/osiris/releases"`. `showVersion` fills
      `version-title`, `version-loading` and `version-game` with `"Version " + version`, and
      `"Version dev"` when there is no `version.js` (a dev page).
      Check: `node web/tests/version-test.mjs` prints `version test: OK`.
- [x] 2.2 `web/index.html` loads `<script src="version.js"></script>` before the `main.js`
      module, puts `id="version-title"` in `#start`'s credits next to a link to the releases
      page, `id="version-loading"` under the loading bar, and `id="version-game"` after the
      in-game bar's buttons, styled small and muted with the classes already there.
      Check: `sh web/tests/version-check.sh AC-1` prints `AC-1: PASS`.
- [x] 2.3 `web/main.js` imports `showVersion` and calls it once with
      `globalThis.osirisVersion` when the module starts.
      Check: `node --check web/main.js` passes.

## 3. Docs and the gate

- [x] 3.1 `scripts/check.sh`: add `echo "== version test"` and
      `node web/tests/version-test.mjs` after the boot test.
      Check: `scripts/check.sh` ends with `CHECK OK`.
- [x] 3.2 `docs/STATUS.md`, section "2. Works": one bullet, **The page shows which version
      runs.**, saying where the name shows, naming `web-version`, and giving the AC-1 command.
      Check: `git diff --stat` shows `docs/STATUS.md`.
- [x] 3.3 `scripts/check.sh` ends with `CHECK OK`, then `scripts/openspec archive web-version -y`
      and `scripts/openspec validate --all --strict` passes.
      Check: both commands exit 0.
