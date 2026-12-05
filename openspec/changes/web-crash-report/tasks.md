# web-crash-report: tasks

The work landed on the branch `gul-2718-factory-osiris-after-a-crash-or-freeze-t` before this
change was written up; each box below names the check that was run when it was ticked.

## 1. The record the page keeps

- [x] 1.1 Add `web/crash.js` with `createCrash({ storage, now, setTimer, clearTimer, state })`:
      one session under `KEY = "osiris.crash"`, `running`, `startedAt`, `beatAt`, `state`,
      `lines`, `panic`; `write()` on every change. Nothing touches the browser from inside the
      module: `main.js` hands it `localStorage` and the clock.
      Check: `node --check web/crash.js` passes.
- [x] 1.2 Keep the log: `line(text)` appends and trims to `MAX_LINES` (500), so a long session
      never grows the record without bound.
      Check: `node web/tests/crash-test.mjs` covers the trim.
- [x] 1.3 Heartbeat: `start(state)` writes the first record at once and then `beat(state)` every
      `HEARTBEAT_MS` (2000 ms) with the game state `main.js`'s `crashState()` gives it, so a
      freeze shows the last moment the page was alive.
      Check: `node web/tests/crash-test.mjs` covers the beat and the state it keeps.
- [x] 1.4 Panic: `panic(where, error)` stores `{ where, error, at }`, sets `running = false` and
      stops the heartbeat. `main.js` calls it from `window` `error` and `unhandledrejection`.
      Check: `node web/tests/crash-test.mjs` covers `window` and `promise` panics.
- [x] 1.5 Clean exit: `close()` sets `running = false` without a panic; `main.js` calls it on
      `pagehide`, which is a deliberate reload, not a death.
      Check: `node web/tests/crash-test.mjs` covers the clean exit.

## 2. The report the next load offers

- [x] 2.1 `lastSession(storage)` returns the record or `null` when there is none, or when the JSON
      is not a record any more (a half-written key, another page's key). Every storage call is in
      a `try`.
      Check: `node web/tests/crash-test.mjs` covers a junk record.
- [x] 2.2 `reportFor(session, at)` returns `null` for a clean exit, a missing record or a lost
      record, else `{ name, text }` where the name is `osiris-crash-<time>.txt` and the text has
      the page, the last heartbeat, the exit (`panic` or `unclean`) and the last log lines.
      Check: `node web/tests/crash-test.mjs` — the same session and moment give the same name.
- [x] 2.3 `offerReport(session, { document, url, at, delay })` downloads the report through
      `web/saves.js` `download` (the Saves panel's object URL and temporary `<a download>`), and
      returns the report or `null`.
      Check: `node web/tests/crash-test.mjs` covers the download and the no-report case.
- [x] 2.4 `web/main.js` offers the last visit's report on boot and logs
      `osiris web: offered the crash report <name>`.
      Check: `node --check web/main.js` passes.

## 3. The gate and the docs

- [x] 3.1 `web/tests/crash-check.sh` (AC-1) runs `node web/tests/crash-test.mjs`, and
      `scripts/check.sh` runs the crash test after the web-version check.
      Check: `sh web/tests/crash-check.sh AC-1` prints `crash-test: OK` and `AC-1: PASS`.
- [x] 3.2 `docs/STATUS.md`, section "2. Works": one bullet, **A crash or a freeze leaves a
      report.**, saying the record holds the last 500 lines and the state every 2 seconds, the
      next load offers `osiris-crash-<time>.txt` after a freeze, a closed tab or a panic, a clean
      exit offers nothing, and names the test command.
      Check: `node web/tests/crash-test.mjs` prints `crash-test: OK`.
- [x] 3.3 The whole gate: `sh scripts/check.sh` ends with `CHECK OK`, which includes
      `sh web/tests/crash-check.sh AC-1` and the web-version check from #13.
      Check: `sh scripts/check.sh | tail -3` prints `CHECK OK`.
