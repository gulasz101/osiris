# web-crash-report: the page leaves a report when it dies

## Why
Wojtek, 2026-12-03 (GUL-2718): the browser build freezes on his phone and there is nothing to look
at afterwards — the tab is gone, the console went with it, and the only thing left is "it froze".
The desktop binary he can run under a debugger; a wasm page that died has to write its own last
words while it is alive.

So the page keeps a small record of the visit in its own storage, and the next load offers it back
as a text file he can send on.

## What changes
- `web/crash.js` (new): `createCrash({ storage, now, state })` keeps one record under the
  localStorage key `osiris.crash` while the page plays — the last `MAX_LINES` (500) log lines, the
  game state written on a heartbeat every `HEARTBEAT_MS` (2000 ms), and the panic when there was
  one. `panic(where, error)` records where it came from, the message and the moment, and stops the
  heartbeat; `close()` records a clean exit.
- `lastSession(storage)` reads the record the last visit left, `reportFor(session, at)` turns it
  into `{ name: "osiris-crash-<time>.txt", text }` or `null`, and `offerReport(session, options)`
  downloads it through the same object-URL path the Saves panel uses (`web/saves.js` `download`).
- `web/main.js`: wires the console (`crash.line`), the game state (`crashState()`), `window`
  `error` and `unhandledrejection` (`crash.panic`), the `pagehide` clean exit (`crash.close`), and
  offers the last visit's report on boot, logging the name it offered.
- `web/tests/crash-test.mjs` and `web/tests/crash-check.sh` (AC-1) prove the record, the report,
  the panic case and the clean exit against a fake storage and a fake clock; `scripts/check.sh`
  runs them.
- `docs/STATUS.md` says so.

## What does not change
- The game (`crates/`, `osiris-sim`) and its rules. Nothing here reaches the engine.
- The desktop build: `web/` is the wasm page only.
- Nothing is uploaded anywhere: the record lives in the page's own storage and the report is a
  local download.
