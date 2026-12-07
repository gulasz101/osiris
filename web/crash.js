// web/crash.js — the record the page keeps in localStorage while it plays, and the report it
// offers to download on the next load after a freeze, a closed tab or a panic.
//
// The record is small on purpose: the last MAX_LINES log lines, each stamped with the
// milliseconds since the visit started, the game state at the last heartbeat (every
// HEARTBEAT_MS), and the panic when there was one. It is written while the game plays, so a
// page that is killed — a frozen tab, a closed browser, a wasm abort — leaves enough behind for
// the next load to say what happened. A page that closed the game has `running: false` and
// gives no report.
//
// Nothing here touches the browser unless it is handed one: main.js gives it `localStorage`,
// the clock and the timer, and web/tests/crash-test.mjs gives it a Map, a clock it moves by
// hand and a timer it fires, so the whole record and report can be tested without a browser.

import { download } from "./saves.js";

/** The log lines the record keeps; the oldest ones are dropped as new ones arrive. */
export const MAX_LINES = 3000;

/** How often the game state is written while the page plays, in milliseconds. */
export const HEARTBEAT_MS = 2000;

/** The localStorage key the record lives under. One page, one record. */
export const KEY = "osiris.crash";

/**
 * What an error reads as in the record and the report. `JSON.stringify` cannot carry an
 * `Error` (its own properties are not enumerable), so the record keeps the message.
 *
 * @param {unknown} error
 * @returns {string}
 */
function errorText(error) {
    if (error && error.message !== undefined) return String(error.message);
    return String(error);
}

/**
 * The moment a report is made, as the letters and digits an `osiris-crash-*.txt` name may
 * hold: `2026-12-05T01-39-13-000Z` with the `:` and `.` turned into `-`.
 *
 * @param {number} at - milliseconds since the epoch.
 * @returns {string}
 */
function stampFor(at) {
    const date = new Date(Number(at));
    if (Number.isNaN(date.getTime())) return "unknown";
    return date.toISOString().replace(/[:.]/g, "-");
}

/**
 * The report's text: what the page was, what it was doing at its last heartbeat, how it
 * ended, the game state and the log lines it kept.
 *
 * @param {object} session - the record `lastSession` read.
 * @param {number} at - when the report is made, in milliseconds.
 * @param {string[]} lines - the log lines the record kept.
 * @returns {string}
 */
function reportText(session, at, lines) {
    const state = session.state === undefined ? "null" : JSON.stringify(session.state);
    const beatAt = session.beatAt === undefined ? "never" : String(session.beatAt);
    const out = [];
    out.push("Osiris web crash report");
    out.push("=======================");
    out.push("");
    out.push("Report made at: " + stampFor(at) + " (" + at + " ms)");
    out.push("Session started at: " + stampFor(session.startedAt) + " (" + session.startedAt + " ms)");
    out.push("Last heartbeat: " + beatAt + " ms");
    out.push("");
    if (session.panic) {
        out.push("Exit: panic at " + session.panic.where + " (" + session.panic.at + " ms)");
        out.push("Panic: " + session.panic.where + ": " + session.panic.error);
    } else {
        out.push("Exit: unclean — the page stopped without closing the game.");
    }
    out.push("");
    out.push("Game state at the last heartbeat:");
    out.push(state);
    out.push("");
    out.push("Log (the last " + lines.length + " lines the page kept):");
    for (const line of lines) out.push(line);
    out.push("");
    return out.join("\n");
}

/**
 * The screen and mission a log line names, or `prev` unchanged when it names neither. The game
 * logs `osiris web: page <name>` on each menu page and `osiris web: city <m> started` when a
 * city begins (`<m>` is a mission number or `map`), so the record can follow the game and not
 * stay on the loading step it started from.
 *
 * @param {{stage: unknown, mission: unknown}|null} prev - the screen and mission so far.
 * @param {unknown} text - one log line, as `main.js` gives it (`"log: osiris web: ..."`).
 * @returns {{stage: unknown, mission: unknown}} the new state, or `prev` when the line says
 *   nothing about the screen.
 */
export function stateFromLine(prev, text) {
    const line = String(text);
    const mission0 = prev && typeof prev === "object" ? prev.mission : null;
    const city = /osiris web: city (\S+) started/.exec(line);
    if (city) {
        const mission = city[1] === "map" ? "map" : Number(city[1]);
        return { stage: "city", mission: Number.isNaN(mission) ? city[1] : mission };
    }
    const page = /osiris web: page (\S+)/.exec(line);
    if (page) return { stage: "page " + page[1], mission: mission0 };
    return prev;
}

/**
 * Watch one page's play: write the record while it plays, record a panic, and close it on a
 * clean exit.
 *
 * @param {object} options
 * @param {Storage} options.storage - where the record goes (localStorage in the page).
 * @param {() => number} [options.now] - the clock, in milliseconds.
 * @param {(fn: () => void, ms: number) => number} [options.setTimer] - `setInterval`.
 * @param {(id: number) => void} [options.clearTimer] - `clearInterval`.
 * @param {() => unknown} [options.state] - the game state as it is at the heartbeat, so the
 *   record says where the page was at the beat and not where it was at load.
 * @returns {{start: (state: unknown) => void, line: (text: unknown) => void,
 *   beat: (state?: unknown) => void, panic: (where: string, error: unknown) => void,
 *   close: () => void}}
 */
export function createCrash({
    storage,
    now = () => Date.now(),
    setTimer = setInterval,
    clearTimer = clearInterval,
    state: stateNow = null,
}) {
    /** The session as this page holds it, so a full storage still keeps the lines in memory. */
    let session = null;
    /** The heartbeat's timer id, or null when there is no heartbeat. */
    let timer = null;

    /** Write the session out. A full or blocked storage must not stop the game. */
    function write() {
        if (!session || !storage) return;
        try {
            storage.setItem(KEY, JSON.stringify(session));
        } catch (err) {
            // The record is a courtesy; the game goes on without it.
        }
    }

    function stopHeartbeat() {
        if (timer === null) return;
        clearTimer(timer);
        timer = null;
    }

    /**
     * The state the heartbeat writes: the page's own provider when it gave one, so the beat
     * carries the game state as it is now. Without a provider the last state is kept.
     */
    function stateAtBeat() {
        if (typeof stateNow !== "function") return undefined;
        try {
            return stateNow();
        } catch (err) {
            // The record is a courtesy; a state that cannot be read is the one already kept.
            return undefined;
        }
    }

    /** The heartbeat: the game state as it is now, so a freeze shows the last moment it lived. */
    function beat(state) {
        if (!session) return;
        if (state !== undefined) session.state = state;
        session.beatAt = now();
        write();
    }

    /** A new session, running, with its own state, no lines and a heartbeat. */
    function start(state) {
        stopHeartbeat();
        const at = now();
        session = {
            running: true,
            startedAt: at,
            beatAt: at,
            state: state === undefined ? null : state,
            lines: [],
            panic: null,
        };
        write();
        timer = setTimer(() => beat(stateAtBeat()), HEARTBEAT_MS);
    }

    /**
     * Keep one log line, stamped with the milliseconds since the visit started, so a freeze can
     * be told from a slow loop; the record holds the last MAX_LINES of them.
     */
    function line(text) {
        if (!session) return;
        session.lines.push("+" + (now() - session.startedAt) + " " + String(text));
        if (session.lines.length > MAX_LINES) session.lines.splice(0, session.lines.length - MAX_LINES);
        write();
    }

    /** Record a panic where it came from, and stop the heartbeat: the page is gone. */
    function panic(where, error) {
        if (!session) return;
        stopHeartbeat();
        session.panic = { where: String(where), error: errorText(error), at: now() };
        session.running = false;
        write();
    }

    /** A clean exit: the game was closed on purpose, so the next load has no report to give. */
    function close() {
        if (!session) return;
        stopHeartbeat();
        session.running = false;
        session.beatAt = now();
        write();
    }

    return { start, line, beat, panic, close };
}

/**
 * The record the last visit left in `storage`, or null when there is none or it is not JSON
 * any more (a half-written record, a key another page used).
 *
 * @param {Storage} storage
 * @returns {object|null}
 */
export function lastSession(storage) {
    if (!storage) return null;
    let raw = null;
    try {
        raw = storage.getItem(KEY);
    } catch (err) {
        return null;
    }
    if (raw === null || raw === undefined) return null;
    try {
        const session = JSON.parse(raw);
        if (!session || typeof session !== "object" || Array.isArray(session)) return null;
        return session;
    } catch (err) {
        return null;
    }
}

/**
 * The report a record deserves: null for a clean exit or no record at all, otherwise
 * `{ name, text }` — `text` for the player to read, `name` the file it downloads as.
 *
 * @param {object|null} session - the record `lastSession` read.
 * @param {number} at - when the next load is offering it, in milliseconds.
 * @returns {{name: string, text: string}|null}
 */
export function reportFor(session, at) {
    if (!session || typeof session !== "object") return null;
    // A clean exit said so and recorded no panic: there is nothing to report.
    if (!session.running && !session.panic) return null;
    const when = Number(at);
    const lines = Array.isArray(session.lines) ? session.lines.map((line) => String(line)) : [];
    return {
        name: "osiris-crash-" + stampFor(when) + ".txt",
        text: reportText(session, when, lines),
    };
}

/**
 * Offer the report `session` deserves as a download, through the page's own `download` (the
 * same object URL on a temporary `<a download>` the Saves panel uses). Returns the report, or
 * null when there is nothing to offer.
 *
 * @param {object|null} session - the record `lastSession` read.
 * @param {{document?: Document, url?: typeof URL, at?: number, delay?: number}} [options]
 * @returns {{name: string, text: string}|null}
 */
export function offerReport(session, options = {}) {
    const at = options.at === undefined ? Date.now() : options.at;
    const report = reportFor(session, at);
    if (!report) return null;
    const blob = new Blob([report.text], { type: "text/plain;charset=utf-8" });
    download(blob, report.name, { document: options.document, url: options.url, delay: options.delay });
    return report;
}
