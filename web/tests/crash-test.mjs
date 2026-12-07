// Unit test for web/crash.js: the record the page keeps in localStorage while it plays
// (the last log lines, a heartbeat with the game state, the crash itself), and the report
// it offers to download on the next load after a freeze or a crash.
//
// No browser and no game data: a Map stands in for localStorage, the clock and the
// heartbeat's timer are handed in, and every log line below is made up.
// Run with `node web/tests/crash-test.mjs`.
//
// The contract web/crash.js has to keep (web-crash-report, AC-1; the ring size it keeps
// is the one web-crash-log-3000, AC-1 names):
//
//   MAX_LINES = 3000          the log lines the record keeps
//   HEARTBEAT_MS = 2000       how often the game state is written while it plays
//
//   createCrash({ storage, now, setTimer, clearTimer }) -> {
//     start(state)             a new session, running, heartbeat every HEARTBEAT_MS
//     line(text)               keep one log line (the last MAX_LINES, oldest dropped)
//     beat(state)              write the session now, with `state` (the last one if none)
//     panic(where, error)      record the panic and stop the heartbeat
//     close()                  a clean exit: stop the heartbeat, the session is not running
//   }
//
//   The session stored is `{ running, startedAt, beatAt, state, lines, panic }`, where
//   `panic` is `{ where, error, at }` or null.
//
//   lastSession(storage)                 the session, or null when it is absent or not JSON
//   reportFor(session, at)               null for a clean exit, else { name, text }
//   offerReport(session, { document, url, at })  the same report, downloaded, or null
//
//   The report's `text` has the kept lines one per line in order, the game state as one
//   line of JSON (`JSON.stringify(state)`), the last heartbeat's `beatAt` in milliseconds,
//   and the word `panic` with the panic's `where` and error, or `unclean` when the page
//   just went away. Its `name` is `osiris-crash-<stamp>.txt`, built from `at`.

import { HEARTBEAT_MS, MAX_LINES, createCrash, lastSession, offerReport, reportFor } from "../crash.js";

// The acceptance criterion this file checks. The factory reads one line per AC, so the
// detailed `FAIL:` lines go to stderr and the last line of stdout is the AC line.
const AC = "AC-1";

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

/** A localStorage stand-in: a Map behind getItem/setItem/removeItem, and the writes it saw. */
function fakeStorage() {
    const data = new Map();
    const writes = [];
    return {
        data,
        writes,
        getItem(key) {
            return data.has(key) ? data.get(key) : null;
        },
        setItem(key, value) {
            data.set(key, String(value));
            writes.push(key);
        },
        removeItem(key) {
            data.delete(key);
        },
    };
}

/** A clock the test moves by hand. */
function fakeClock(at = 1_700_000_000_000) {
    return {
        now: () => at,
        set(ms) {
            at = ms;
        },
    };
}

/** A setInterval stand-in: it remembers what was scheduled, and the test fires it. */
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
        fire() {
            for (const { fn } of [...timers.values()]) fn();
        },
    };
}

/** A `document` and a `URL` that record the download web/saves.js starts. */
function fakeDownload() {
    const appended = [];
    const links = [];
    const created = [];
    const revoked = [];
    const document = {
        body: { appendChild: (el) => appended.push(el) },
        createElement(tag) {
            const link = {
                tag,
                href: "",
                download: "",
                hidden: false,
                clicks: 0,
                click() {
                    this.clicks += 1;
                },
                remove() {
                    const i = appended.indexOf(this);
                    if (i >= 0) appended.splice(i, 1);
                },
            };
            links.push(link);
            return link;
        },
    };
    const url = {
        createObjectURL(blob) {
            created.push(blob);
            return "blob:osiris-crash-" + created.length;
        },
        revokeObjectURL(href) {
            revoked.push(href);
        },
    };
    return { document, url, appended, links, created, revoked };
}

// ── The two numbers AC-1 names ─────────────────────────────────────
check("the last 3000 log lines", MAX_LINES, 3000);
check("the heartbeat every 2 seconds", HEARTBEAT_MS, 2000);

/** A crash watcher over `storage`, with the clock and the timer the test drives. */
function watcher(storage, clock, timer) {
    return createCrash({
        storage,
        now: clock.now,
        setTimer: timer.setTimer,
        clearTimer: timer.clearTimer,
    });
}

// ── A session: the game state, the lines and the ring of 3000 ──────
const storage = fakeStorage();
const clock = fakeClock();
const timer = fakeTimer();
const crash = watcher(storage, clock, timer);

crash.start({ city: "Nubt", month: 1, year: 1 });
checkTrue("the session reaches localStorage", storage.writes.length > 0);
check("the session says the page is playing", lastSession(storage).running, true);
check("the session keeps the game state", lastSession(storage).state, { city: "Nubt", month: 1, year: 1 });
check("a session starts with no lines", lastSession(storage).lines, []);

for (let i = 1; i <= 3020; i += 1) crash.line("osiris web: line " + i);

const kept = lastSession(storage).lines;
check("the record keeps 3000 lines", kept.length, 3000);
check("the record keeps more than the old 500", kept.length > 500, true);
// Every kept line carries its `+<ms> ` stamp; the clock has not moved since the start.
check("the oldest lines are dropped", kept[0], "+0 osiris web: line 21");
check("the newest line is last", kept[kept.length - 1], "+0 osiris web: line 3020");

// A line is a string, and 3000 is a ceiling, not a target: a short session keeps what it has.
const short = fakeStorage();
const shortClock = fakeClock();
const shortTimer = fakeTimer();
const shortCrash = watcher(short, shortClock, shortTimer);
shortCrash.start({ city: "Nubt", month: 1, year: 1 });
shortCrash.line("one");
shortCrash.line("two");
check("a short session keeps its lines", lastSession(short).lines, ["+0 one", "+0 two"]);

// A session exactly at the ceiling keeps every line: nothing is dropped before 3000.
const full = fakeStorage();
const fullClock = fakeClock();
const fullTimer = fakeTimer();
const fullCrash = watcher(full, fullClock, fullTimer);
fullCrash.start({ city: "Nubt", month: 1, year: 1 });
for (let i = 1; i <= 3000; i += 1) fullCrash.line("osiris web: line " + i);
check("exactly 3000 lines are all kept", lastSession(full).lines.length, 3000);
check("the first of 3000 lines is kept", lastSession(full).lines[0], "+0 osiris web: line 1");

// ── The heartbeat: the state written every 2 seconds ───────────────
check("one heartbeat is scheduled", timer.timers.size, 1);
check("the heartbeat is every 2 seconds", [...timer.timers.values()][0].ms, HEARTBEAT_MS);

clock.set(1_700_000_002_500);
crash.beat({ city: "Nubt", month: 2, year: 1 });
check("a beat writes the state and the moment", [lastSession(storage).state.month, lastSession(storage).beatAt],
    [2, 1_700_000_002_500]);

clock.set(1_700_000_004_500);
timer.fire();
check("the heartbeat writes its own beat", lastSession(storage).beatAt, 1_700_000_004_500);
check("the heartbeat keeps the last state", lastSession(storage).state, { city: "Nubt", month: 2, year: 1 });

// ── The next load after a freeze or a closed tab ───────────────────
//
// Nothing called close(), so the record left in storage still says the page was playing:
// that is an unclean exit, and it must give a report.
const unclean = lastSession(storage);
check("an unclean exit is still running", unclean.running, true);

const at = 1_700_000_100_000;
const report = reportFor(unclean, at);
checkTrue("an unclean exit has a report", !!report);
checkTrue("the report is a text file called osiris-crash-*.txt",
    /^osiris-crash-[A-Za-z0-9._-]+\.txt$/.test(report.name));
check("the same session and moment give the same name", reportFor(unclean, at).name, report.name);
checkTrue("the report keeps the last line", report.text.includes("osiris web: line 3020"));
checkTrue("the report keeps the oldest line it still has", report.text.includes("osiris web: line 21"));
check("the report keeps all 3000 lines, not the old 500",
    report.text.split("\n").filter((line) => /^\+\d+ osiris web: line \d+$/.test(line)).length, 3000);
checkTrue("the report keeps the lines in order",
    report.text.indexOf("osiris web: line 21") < report.text.indexOf("osiris web: line 3020"));
checkTrue("the report has the game state as JSON", report.text.includes(JSON.stringify(unclean.state)));
checkTrue("the report says when the page last beat", report.text.includes(String(unclean.beatAt)));
checkTrue("the report says the exit was unclean", /unclean/i.test(report.text));

const offer = fakeDownload();
const offered = offerReport(unclean, { document: offer.document, url: offer.url, at, delay: 0 });
checkTrue("an unclean exit offers a download", !!offered);
check("offering downloads the report at once", [offer.links.length, offer.links[0].clicks], [1, 1]);
check("the download is named after the report", offer.links[0].download, offered.name);
check("the download is not left on the page", offer.appended.length, 0);
check("the offered report is the report for that session", offered.text, report.text);
check("the downloaded bytes are the report", await offer.created[0].text(), offered.text);

// ── The next load after a panic ────────────────────────────────────
const panicStorage = fakeStorage();
const panicClock = fakeClock();
const panicTimer = fakeTimer();
const crashed = watcher(panicStorage, panicClock, panicTimer);

crashed.start({ city: "Nubt", month: 3, year: 2 });
crashed.line("osiris web: before the panic");
panicClock.set(1_700_000_003_000);
crashed.panic("run", new Error("boom in the render loop"));

check("a panic stops the heartbeat", panicTimer.timers.size, 0);
const crashRecord = lastSession(panicStorage);
check("the panic is recorded where it came from", crashRecord.panic.where, "run");
checkTrue("the panic keeps the error", String(crashRecord.panic.error).includes("boom in the render loop"));
check("the panic keeps the moment", crashRecord.panic.at, 1_700_000_003_000);

const panicReport = reportFor(crashRecord, panicClock.now() + 5000);
checkTrue("a panic has a report", !!panicReport);
checkTrue("the report says it was a panic", /panic/i.test(panicReport.text));
checkTrue("the report has where the panic came from", panicReport.text.includes("run"));
checkTrue("the report carries the error", panicReport.text.includes("boom in the render loop"));
checkTrue("the report carries the last lines", panicReport.text.includes("osiris web: before the panic"));

const panicOffer = fakeDownload();
const panicOffered = offerReport(crashRecord, { document: panicOffer.document, url: panicOffer.url, delay: 0 });
checkTrue("a panic offers a download", !!panicOffered);
check("the panic report is downloaded once", [panicOffer.links.length, panicOffer.links[0].clicks], [1, 1]);
check("the panic download's bytes are the report", await panicOffer.created[0].text(), panicOffered.text);

// ── The next load after a clean exit ───────────────────────────────
const cleanStorage = fakeStorage();
const cleanClock = fakeClock();
const cleanTimer = fakeTimer();
const clean = watcher(cleanStorage, cleanClock, cleanTimer);

clean.start({ city: "Nubt", month: 4, year: 1 });
clean.line("osiris web: game over");
cleanClock.set(1_700_000_005_000);
clean.close();

check("a clean exit stops the heartbeat", cleanTimer.timers.size, 0);
check("a clean exit has no report", reportFor(lastSession(cleanStorage), cleanClock.now()), null);

const cleanOffer = fakeDownload();
check("a clean exit offers no download",
    offerReport(lastSession(cleanStorage), { document: cleanOffer.document, url: cleanOffer.url }), null);
check("a clean exit clicks nothing", cleanOffer.links.length, 0);

// A page's first visit, and a record that is not JSON any more, are no reports either.
check("no session, no report", reportFor(null, at), null);
check("no session, no download", offerReport(null, { document: cleanOffer.document, url: cleanOffer.url }), null);

const junk = fakeStorage();
junk.setItem("osiris.crash", "{not json");
check("a lost record is no session", lastSession(junk), null);
check("a lost record has no report", reportFor(lastSession(junk), at), null);

// A new session over an old record starts with its own state and no lines: the report
// for the old one was offered before it started.
const nextClock = fakeClock(1_700_000_200_000);
const nextTimer = fakeTimer();
const next = watcher(storage, nextClock, nextTimer);
next.start({ city: "Thebes", month: 1, year: 1 });
check("a new session keeps its own state", lastSession(storage).state, { city: "Thebes", month: 1, year: 1 });
check("a new session starts with no lines", lastSession(storage).lines, []);

// ── The AC line the factory reads ───────────────────────────────────
if (failures.length > 0) {
    console.error("crash-test: " + failures.length + " failed");
    console.log(AC + ": FAIL " + failures[0]);
    process.exit(1);
}
console.log(AC + ": PASS");
