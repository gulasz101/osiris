// Unit test for the two things web-crash-state adds to web/crash.js: `stateFromLine`, which
// follows the game's screen and mission from its own log lines, and the `+<ms> ` stamp every
// kept line carries — the milliseconds since the visit started.
//
// No browser and no game data: a Map stands in for localStorage, the clock is moved by hand,
// the heartbeat's timer is fired by the test, and every log line below is made up.
// Run with `node web/tests/crash-state-test.mjs`.
//
// The contract web/crash.js has to keep (web-crash-state, AC-1):
//
//   stateFromLine(prev, text) -> { stage, mission }
//     "log: osiris web: city 4 started"    -> { stage: "city", mission: 4 }
//     "log: osiris web: city map started"  -> { stage: "city", mission: "map" }
//     "log: osiris web: page briefing"     -> { stage: "page briefing", mission: <prev.mission> }
//     "log: osiris web: city month 7"      -> prev, unchanged
//     any other line                       -> prev, unchanged
//
//   line(text) keeps `+<ms> text`, where <ms> is now() minus the session's startedAt.

import * as crashModule from "../crash.js";

// The one acceptance criterion this file checks. The factory reads one line per AC, so the
// detailed `FAIL:` lines go to stderr and the last line of stdout is the AC line.
const AC = "AC-1";

// Read through the namespace so a missing export is a recorded failure and not a module that
// refuses to link: the check still has to print its AC line and exit 1.
const { createCrash, lastSession, stateFromLine } = crashModule;

const failures = [];

function fail(reason) {
    failures.push(reason);
    console.error("FAIL: " + reason);
}

function check(name, actual, expected) {
    const a = JSON.stringify(actual);
    const e = JSON.stringify(expected);
    if (a !== e) fail(name + ": got " + a + ", want " + e);
}

function checkTrue(name, actual) {
    if (!actual) fail(name);
}

/** Run `fn`, turning a throw into one recorded failure, so the AC line is still printed. */
function attempt(name, fn) {
    try {
        return fn();
    } catch (err) {
        fail(name + ": threw " + (err && err.message !== undefined ? err.message : err));
        return undefined;
    }
}

// ── stateFromLine: the screen and mission the game logs ─────────────
check("stateFromLine is exported by web/crash.js", typeof stateFromLine, "function");

const menu = { stage: "menu", mission: null };

const atCity = attempt("the city-started line", () =>
    stateFromLine(menu, "log: osiris web: city 4 started"));
check('"city 4 started" is the city screen of mission 4', atCity, { stage: "city", mission: 4 });

const atMap = attempt("the map-started line", () =>
    stateFromLine(menu, "log: osiris web: city map started"));
check('"city map started" is the city screen of a map', atMap, { stage: "city", mission: "map" });

const atPage = attempt("the page line", () =>
    stateFromLine({ stage: "city", mission: 3 }, "log: osiris web: page briefing"));
check("a page line is that screen and keeps the mission", atPage, { stage: "page briefing", mission: 3 });

const city3 = { stage: "city", mission: 3 };
check('"city month 7" keeps the screen and the mission', attempt("the month line", () =>
    stateFromLine(city3, "log: osiris web: city month 7")), city3);

const briefing4 = { stage: "page briefing", mission: 4 };
check("any other line keeps the state it was given", attempt("an unrelated line", () =>
    stateFromLine(briefing4, "log: osiris web: line that says nothing about the screen")), briefing4);

// A visit that starts on the menu, opens a page, starts city 4 and goes back to a page:
// the record follows the screen and keeps the mission the city line gave it.
let followed = menu;
followed = attempt("the menu to page step", () =>
    stateFromLine(followed, "log: osiris web: page briefing"));
followed = attempt("the page to city step", () =>
    stateFromLine(followed, "log: osiris web: city 4 started"));
followed = attempt("the city to page step", () =>
    stateFromLine(followed, "log: osiris web: page success"));
check("the record follows the game's screen and keeps its mission", followed,
    { stage: "page success", mission: 4 });

// ── line: the milliseconds since the visit started ──────────────────
/** A localStorage stand-in: a Map behind getItem/setItem, as web/tests/crash-test.mjs uses. */
function fakeStorage() {
    const data = new Map();
    return {
        data,
        getItem(key) {
            return data.has(key) ? data.get(key) : null;
        },
        setItem(key, value) {
            data.set(key, String(value));
        },
        removeItem(key) {
            data.delete(key);
        },
    };
}

/** A clock the test moves by hand. */
function fakeClock(at) {
    return {
        now: () => at,
        set(ms) {
            at = ms;
        },
    };
}

/** A setInterval stand-in: the test owns the timer and can count it. */
function fakeTimer() {
    const timers = new Map();
    let next = 1;
    return {
        timers,
        setTimer(fn, ms) {
            const id = next;
            next += 1;
            timers.set(id, { fn, ms });
            return id;
        },
        clearTimer(id) {
            timers.delete(id);
        },
    };
}

const storage = fakeStorage();
const clock = fakeClock(1000);
const timer = fakeTimer();
const crash = createCrash({
    storage,
    now: clock.now,
    setTimer: timer.setTimer,
    clearTimer: timer.clearTimer,
});

crash.start({ stage: "menu", mission: null });

clock.set(1250);
crash.line("log: x");
check("a kept line starts with the milliseconds since the visit started",
    lastSession(storage).lines, ["+250 log: x"]);

clock.set(2250);
crash.line("log: y");
check("each kept line carries its own moment since the visit started",
    lastSession(storage).lines, ["+250 log: x", "+1250 log: y"]);

// ── The AC line the factory reads ───────────────────────────────────
if (failures.length > 0) {
    console.error("crash-state-test: " + failures.length + " failed");
    console.log(AC + ": FAIL " + failures[0]);
    process.exit(1);
}
console.log(AC + ": PASS");
