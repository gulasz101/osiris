# web-crash-state: the crash record says where the game was and when

## Why
Wojtek, 2026-12-06 (GUL-2908): the page froze right after `osiris web: city 4 started`, and the
crash record it left said `{"phase":"running","stage":"menu","mission":null,...}` after nine months
of city 3. It carried no memory number and no time per log line, so the record could not say
whether the freeze was an endless loop or the wasm running out of memory.

The state was stale because `crashState()` reported the loading step (`gameStage`) and the
`?mission=` query, neither of which changes once the menu is up. The game itself logs the screen
and the mission, so the record can follow those lines. The wasm exports `init()` returned were
thrown away, and `exports.memory` is the memory the freeze would have grown.

## What changes
- `web/crash.js`: `stateFromLine(prev, text)` reads `osiris web: city <m> started` and
  `osiris web: page <name>` into `{ stage, mission }` and keeps `prev` for any other line. `line`
  prefixes each kept line with `+<ms> `, the milliseconds since the visit started.
- `web/main.js`: the console hook feeds every line through `stateFromLine`; `crashState()` reports
  that screen and mission once the game logged one, the loading step and `?mission=` before that,
  and adds `wasmBytes` (the memory `init()` returned) and `jsHeap` (`performance.memory` when the
  browser gives it).
- `scripts/check.sh`: runs `web/tests/crash-state-test.mjs` after the crash test.
- `docs/STATUS.md`: the crash report bullet says what the record now holds.

## What does not change
- The game (`crates/`), its rules and the desktop build. `web/` is the wasm page only.
- The report's file name, the storage key, the 3000-line limit and the heartbeat interval.
