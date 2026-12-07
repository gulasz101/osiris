# web-crash-state: tasks

## 1. The record follows the game and stamps its lines

- [x] 1.1 `web/crash.js`: export `stateFromLine(prev, text)`, which reads
      `osiris web: city <m> started` into `{ stage: "city", mission: <m> or "map" }` and
      `osiris web: page <name>` into `{ stage: "page <name>", mission: prev.mission }`, and returns
      `prev` unchanged for any other line (`osiris web: city month <n>` included).
      Check: `node web/tests/crash-state-test.mjs` prints `AC-1: PASS`.
- [x] 1.2 `web/crash.js` `line(text)` keeps `+<ms> text`, the milliseconds since the session's
      `startedAt` from the injected `now()`, so a freeze can be told from a slow loop.
      Check: `node web/tests/crash-state-test.mjs` and `node web/tests/crash-test.mjs` print
      `AC-1: PASS`.

## 2. The heartbeat says where the game was and how much memory it used

- [x] 2.1 `web/main.js`: the console hook runs every line through `stateFromLine` and
      `crashState()` reports that screen and mission once the game logged one, the loading step
      (`gameStage`) and the `?mission=` value before that.
      Check: `node --check web/main.js` passes.
- [x] 2.2 `web/main.js`: keep the exports `init()` returns; `crashState()` adds
      `wasmBytes: exports.memory.buffer.byteLength` (or `null` before `init` resolved) and
      `jsHeap: performance.memory?.usedJSHeapSize ?? null`.
      Check: `node --check web/main.js` passes.

## 3. The gate and the docs

- [x] 3.1 `scripts/check.sh` runs `node web/tests/crash-state-test.mjs` right after the crash test.
      Check: `scripts/check.sh` ends with `CHECK OK`.
- [x] 3.2 `docs/STATUS.md`, section "2. Works": the crash report bullet says the record now holds
      the screen and mission, the wasm memory and JS heap, and a time per kept line.
      Check: `node web/tests/crash-state-test.mjs` prints `AC-1: PASS`.
- [x] 3.3 `scripts/openspec validate --all --strict` passes and the change is archived.
      Check: `scripts/openspec archive web-crash-state -y` succeeds.
