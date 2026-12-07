import init, {
    debug_city,
    debug_editor,
    debug_menu_buttons,
    debug_top_reads,
    debug_write_user,
    debug_read_user,
    delete_save,
    list_saves,
    mount_exact,
    mount_file,
    mount_lazy,
    mount_user_file,
    read_save,
    set_pick_time,
    set_soak,
    start_game,
    write_save,
} from "./pkg/osiris.js";
import { filesFromDrop, filesFromInput, filesUnder, findGameRoot } from "./folder.js";
import { fitSize } from "./fit.js";
import { count as countGameFiles, register as registerGameFile, totalSize as totalGameBytes } from "./files.js";
import { forget as forgetGameFiles, restore as restoreGameFiles, save as saveGameFiles } from "./opfs.js";
import { createBar } from "./progress.js";
import { STEPS, downloadText, elapsedText, fetchWasm, stepAt } from "./boot.js";
import { download, formatDate, formatSize, saveName, tooBig } from "./saves.js";
import { createCrash, lastSession, offerReport, stateFromLine } from "./crash.js";
import { showVersion } from "./version-ui.js";

let busy = false;

// The refusal `start_game` gives for a folder without the game, so the page can say it
// before it reads a single byte.
const NO_DATA_MESSAGE =
    "This folder does not hold Pharaoh's Data folder. Choose the folder that contains " +
    "Pharaoh.exe (the GOG or Steam installation of Pharaoh + Cleopatra).";

const folderInput = document.getElementById("folder");
const startDiv = document.getElementById("start");
const canvas = document.getElementById("osiris");
const status = document.getElementById("status");
const forgetButton = document.getElementById("forget");
const controls = document.getElementById("controls");
const fullscreenButton = document.getElementById("fullscreen");
const pageButton = document.getElementById("page");
// The title screen's menu: Enter starts the game once the files are known, the label opens
// the folder picker, and Saved games opens the saves manager before the game is running.
const enterButton = document.getElementById("enter");
const chooseLabel = document.getElementById("choose");
const openSavesButton = document.getElementById("open-saves");
const found = document.getElementById("found");
const hint = document.getElementById("hint");
// The loading screen between Enter and the game's first screen.
const loading = document.getElementById("loading");
const loadingText = document.getElementById("loading-text");
const loadingFlavour = document.getElementById("loading-flavour");
// The bar at the bottom while the game files are copied into browser storage.
const progress = createBar(document.getElementById("progress"));

// The build's name in the title screen, the loading screen and the in-game bar.
showVersion(document, globalThis.osirisVersion);

// Where the page is: "choose" (no game files yet), "ready" (files known, Enter shown),
// "starting" (the loading screen is up) or "running" (the game has drawn its first screen).
let phase = "choose";
// The step of the start the game named last (`web::stage`), for the crash record.
let gameStage = null;
// The screen and mission the game itself logged (`stateFromLine`), so the crash record says
// where the game was and not where the page was still loading.
let loggedState = null;
// The wasm exports `init()` returned, so the record can report the memory the game used.
let wasmExports = null;
// The files of the last pick, or null when they came from browser storage.
let pickedFiles = null;

// `?mission=N` starts that mission straight away, as `osiris --mission N` does on the
// desktop. A value that is not a whole number is refused before the game starts.
const missionParam = new URLSearchParams(location.search).get("mission");
let mission = undefined;
if (missionParam !== null) {
    const n = Number(missionParam);
    if (Number.isInteger(n) && n >= 0) {
        mission = n;
    } else {
        console.error("osiris web: mission must be a number, got '" + missionParam + "'");
    }
}
const missionInvalid = missionParam !== null && mission === undefined;

// ── The crash record: what the page was doing, kept while it plays ──
//
// web/crash.js writes the game state every 2 seconds and keeps the last log lines, so a
// frozen tab, a closed browser or a wasm panic leaves a record behind. The next load turns
// that record into `osiris-crash-*.txt` instead of the same freeze with no clue in it.

/** localStorage, or null in a browser that refuses it (private mode, a blocked context). */
function pageStorage() {
    try {
        return globalThis.localStorage ?? null;
    } catch (err) {
        return null;
    }
}

/** One log argument as a line of the record reads it. */
function crashText(value) {
    if (typeof value === "string") return value;
    if (value instanceof Error) return value.message;
    try {
        return JSON.stringify(value) ?? String(value);
    } catch (err) {
        return String(value);
    }
}

/** The game state the heartbeat writes: where the page was when it stopped. */
function crashState() {
    // Before the game logs a screen, the loading step and `?mission=` are all there is.
    const where = loggedState ?? {
        stage: gameStage,
        mission: mission === undefined ? null : mission,
    };
    return {
        phase,
        stage: where.stage,
        mission: where.mission,
        wasmBytes: wasmExports && wasmExports.memory ? wasmExports.memory.buffer.byteLength : null,
        jsHeap: globalThis.performance && globalThis.performance.memory
            ? globalThis.performance.memory.usedJSHeapSize
            : null,
        canvas: canvas.width + "x" + canvas.height,
        files: countGameFiles(),
        pageMs: Math.round(performance.now()),
    };
}

const crash = createCrash({
    storage: pageStorage(),
    now: () => Date.now(),
    setTimer: (fn, ms) => setInterval(fn, ms),
    clearTimer: (id) => clearInterval(id),
    // Every heartbeat takes the state as the page is at that moment, so a report shows where
    // the page was when it stopped, not where it was when it loaded.
    state: crashState,
});

// Every line the page logs goes into the record too, so the report says what it was doing. A
// line that names the screen or a mission also moves the state the heartbeat reports.
for (const level of ["log", "warn", "error"]) {
    const write = console[level].bind(console);
    console[level] = (...args) => {
        const text = level + ": " + args.map(crashText).join(" ");
        loggedState = stateFromLine(loggedState, text);
        crash.line(text);
        write(...args);
    };
}

// A panic out of the wasm, or any other uncaught script error, is the crash the report is for.
// A failed image load is not: those events carry no `error` object.
globalThis.addEventListener("error", (event) => {
    if (!event.error) return;
    crash.panic("window", event.error);
});
globalThis.addEventListener("unhandledrejection", (event) => {
    crash.panic("promise", event.reason);
});

// The record the last visit left behind: after a freeze or a panic it is offered here. Read
// it before `start`, which writes this visit's new session over the same key: the previous
// record would be gone otherwise. A clean exit has none.
const previousCrash = lastSession(pageStorage());

crash.start(crashState());

if (previousCrash) {
    const offered = offerReport(previousCrash, { delay: 1000 });
    if (offered) console.log("osiris web: offered the crash report " + offered.name);
}

// Expose wasm functions on window so the smoke test can call them via page.evaluate().
globalThis.debug_menu_buttons = debug_menu_buttons;
globalThis.debug_editor = debug_editor;
globalThis.debug_city = debug_city;
globalThis.set_soak = set_soak;
globalThis.debug_write_user = debug_write_user;
globalThis.debug_read_user = debug_read_user;
// The paths the soak run's lazy reads cost the most time in (web-perf).
globalThis.debug_top_reads = debug_top_reads;
globalThis.mount_exact = mount_exact;
globalThis.mount_file = mount_file;
globalThis.mount_lazy = mount_lazy;
globalThis.mount_user_file = mount_user_file;
globalThis.start_game = start_game;
// The number `?mission=` gave, so the smoke test can check the URL reached the game.
globalThis.osirisMission = mission;

// The boot line on the title screen: what the page does before its menu can be used.
const boot = document.getElementById("boot");
const bootText = document.getElementById("boot-text");
const bootFill = document.getElementById("boot-fill");

/** Say on the title screen what the page is doing; `fraction` is 0..1, or null for no end. */
function bootSay(text, fraction) {
    if (bootText) bootText.textContent = text;
    if (bootFill) {
        bootFill.style.transform = "scaleX(" + (fraction === null ? 0 : Math.min(1, fraction)) + ")";
        bootFill.parentElement.classList.toggle("done", fraction !== null && fraction >= 1);
    }
}

try {
    // The engine is a 13 MB download on a first visit; count it as it comes in.
    bootSay("Downloading the engine...", 0);
    const wasmUrl = new URL("./pkg/osiris_bg.wasm", import.meta.url);
    wasmExports = await init({
        module_or_path: fetchWasm(wasmUrl, (done, total) => {
            bootSay(downloadText(done, total), total > 0 ? done / total : null);
        }),
    });
    bootSay("Starting the engine...", 1);
    // A visit that restores the game files from browser storage never picks a folder, so
    // the page loading is its start. A pick sets the clock again in `loadFolder`.
    set_pick_time(performance.now());
    console.log("osiris web: ready");
} catch (err) {
    console.error(err);
    status.textContent = "Error: " + err.message;
}

// Restore any persisted user files now that the wasm runtime is initialised.
try {
    await osirisStore.open();
    const stored = await osirisStore.loadAll();
    for (const [p, b] of stored) mount_user_file(p, b);
    console.log("osiris web: restored " + stored.length + " user files");
} catch (err) {
    console.warn("osiris web: persistence unavailable", err);
}

/**
 * Fill the window with the canvas, which is what the game is drawn on: its CSS size is the
 * window's and its bitmap is that size times the device pixel ratio. Winit's web backend
 * watches the canvas and reports the new size as a `Resized` event, which is how the game
 * learns to resize its surface.
 */
function fitCanvas() {
    const size = fitSize(window.innerWidth, window.innerHeight, window.devicePixelRatio);
    canvas.style.width = size.width + "px";
    canvas.style.height = size.height + "px";
    // Assigning the bitmap size clears the canvas, so only do it when it really changes.
    if (canvas.width !== size.pixelWidth || canvas.height !== size.pixelHeight) {
        canvas.width = size.pixelWidth;
        canvas.height = size.pixelHeight;
    }
    console.log("osiris web: set canvas to " + canvas.width + "x" + canvas.height);
    return size;
}

/**
 * Draw the title screen's menu for the current phase: before any files only the picker,
 * with files known a big Enter button and the picker as the second choice, and over a
 * running game a way back to it.
 */
function showMenu() {
    const ready = phase === "ready";
    const running = phase === "running" || phase === "starting";
    if (enterButton) {
        enterButton.hidden = !(ready || running);
        enterButton.textContent = running ? "Back to the game" : "Enter the game";
    }
    if (chooseLabel) {
        // The game cannot be started twice in one page, so a running game hides the picker.
        chooseLabel.hidden = running;
        chooseLabel.textContent = ready ? "Use another Pharaoh folder" : "Choose your Pharaoh folder";
        chooseLabel.classList.toggle("primary", !ready);
    }
    if (openSavesButton) openSavesButton.hidden = false;
    if (hint) hint.hidden = ready || running;
}

/** Say on the title screen which game files the page holds. */
function sayFound(count, bytes, where) {
    if (!found) return;
    const mb = Math.round(bytes / (1024 * 1024));
    found.textContent = "✓ " + count + " game files" + (mb > 0 ? " (" + mb + " MB)" : "") + " " + where + ".";
}

const FLAVOUR = [
    "The scribes are unrolling the maps.",
    "The priests are reading the height of the flood.",
    "The overseers are counting the granaries.",
    "The masons are cutting fresh limestone.",
    "The boatmen are loading the feluccas.",
];
let flavourTimer = 0;
let slowTimer = 0;
const loadingFill = document.getElementById("loading-fill");
const loadingSteps = document.getElementById("loading-steps");
const loadingReload = document.getElementById("loading-reload");
// When Enter was pressed, and when the step on screen began.
let enteredAt = 0;
let stepStartedAt = 0;
let stepIndex = -1;

/**
 * Move the loading bar to `percent` over `ms`. The fill is moved with a CSS transition on
 * `transform`, which the browser runs off the main thread, so it keeps moving while the
 * game's start holds the page.
 */
function moveBar(percent, ms) {
    if (!loadingFill) return;
    loadingFill.style.transition = "transform " + Math.round(ms) + "ms cubic-bezier(0.15, 0.6, 0.35, 1)";
    loadingFill.style.transform = "scaleX(" + Math.max(0, Math.min(100, percent)) / 100 + ")";
}

/** The step list's row for `index`. */
function stepRow(index) {
    return loadingSteps ? loadingSteps.children[index] : null;
}

/** Mark the step on screen done, with how long it took. */
function closeStep(at) {
    const row = stepRow(stepIndex);
    if (!row) return;
    row.classList.remove("now");
    row.classList.add("done");
    const took = row.querySelector(".took");
    if (took) took.textContent = ((at - stepStartedAt) / 1000).toFixed(1) + " s";
}

/**
 * The game is on step `name` (`web::stage`): tick the step before it, light this one, and
 * send the bar towards the step's end. Returns a promise that settles once the browser has
 * painted that, which the game waits for before it does the step's work.
 */
function enterStep(name) {
    gameStage = name;
    const step = stepAt(name);
    if (!step || !loading || loading.hidden) return Promise.resolve();
    const at = performance.now();
    // Steps the game went through without naming them are done too.
    while (stepIndex < step.index) {
        if (stepIndex >= 0) closeStep(at);
        stepIndex += 1;
        stepStartedAt = at;
    }
    const row = stepRow(step.index);
    if (row) row.classList.add("now");
    if (loadingText) loadingText.textContent = STEPS[step.index].label + "...";
    // Most of the way to the step's end over about the time the step takes, then slower,
    // so the bar never sits still and never runs ahead of the game.
    moveBar(step.from + (step.to - step.from) * 0.9, step.expect * 1.6);
    return new Promise((resolve) => {
        // Two frames: the first runs before the paint, the timeout after it. A hidden tab
        // never paints, so the timeout on its own lets the start go on there too.
        requestAnimationFrame(() => setTimeout(resolve, 0));
        setTimeout(resolve, 150);
    });
}

globalThis.osirisStage = enterStep;

/** Put the loading screen up: the steps, the bar at 0 and a line that changes. */
function showLoading() {
    if (!loading) return;
    loading.classList.remove("fade", "failed");
    loading.hidden = false;
    if (loadingReload) loadingReload.hidden = true;
    if (loadingFill) loadingFill.parentElement.classList.remove("done");
    if (loadingText) loadingText.textContent = "Starting the game...";
    if (loadingSteps) {
        loadingSteps.textContent = "";
        for (const step of STEPS) {
            const li = document.createElement("li");
            li.dataset.step = step.name;
            const label = document.createElement("span");
            label.textContent = step.label;
            const took = document.createElement("span");
            took.className = "took";
            li.append(label, took);
            loadingSteps.appendChild(li);
        }
    }
    enteredAt = performance.now();
    stepIndex = -1;
    moveBar(0, 0);
    let i = Math.floor(Math.random() * FLAVOUR.length);
    if (loadingFlavour) loadingFlavour.textContent = FLAVOUR[i];
    flavourTimer = setInterval(() => {
        i = (i + 1) % FLAVOUR.length;
        if (loadingFlavour) loadingFlavour.textContent = FLAVOUR[i];
    }, 2600);
    // A first start after a pick reads the files the menu needs from disk, and a slow disk
    // or graphics card can make it long; say so, so the page never looks stuck.
    slowTimer = setTimeout(() => {
        if (loadingFlavour) loadingFlavour.textContent = "This start is a slow one. The first start after a pick can take a minute.";
        clearInterval(flavourTimer);
    }, 20_000);
}

function stopLoadingTimers() {
    clearInterval(flavourTimer);
    clearTimeout(slowTimer);
}

/** Fade the loading screen out once the game has drawn its first screen. */
function hideLoading() {
    stopLoadingTimers();
    if (!loading || loading.hidden) return;
    loading.classList.add("fade");
    setTimeout(() => {
        loading.hidden = true;
        loading.classList.remove("fade");
    }, 650);
}

// The game calls this (`web::notify_ready`) when it has its first screen: the intro, the
// main menu, or the mission `?mission=` asked for. The bar fills and every step is ticked
// before the screen fades, so the player sees the start finish.
globalThis.osirisReady = () => {
    console.log("osiris web: the game is ready, taking the loading screen down");
    phase = "running";
    // The record says the page reached the game, not just that it was loading.
    crash.beat(crashState());
    if (controls) controls.hidden = false;
    if (loading && !loading.hidden) {
        enterStep(STEPS[STEPS.length - 1].name);
        closeStep(performance.now());
        if (loadingText) loadingText.textContent = "Ready in " + elapsedText(performance.now() - enteredAt) + ".";
        if (loadingFill) loadingFill.parentElement.classList.add("done");
        moveBar(100, 250);
        stopLoadingTimers();
        console.log("osiris web: the start took " + elapsedText(performance.now() - enteredAt));
        setTimeout(hideLoading, 450);
    } else {
        hideLoading();
    }
    showMenu();
};

// The game calls this (`web::notify_failed`) when its start fails after `start_game` has
// returned, which is the graphics. The game cannot start twice in one page, so the way on
// is a reload.
globalThis.osirisFailed = (message) => {
    console.error("osiris web: " + message);
    stopLoadingTimers();
    if (!loading) return;
    loading.classList.add("failed");
    if (loadingText) loadingText.textContent = message;
    if (loadingFlavour) loadingFlavour.textContent = "A browser with WebGPU or WebGL 2 turned on is needed.";
    if (loadingReload) loadingReload.hidden = false;
};

if (loadingReload) loadingReload.addEventListener("click", () => location.reload());

/**
 * Show the canvas and start the game. The game files must be mounted already, either by
 * `loadFolder` from the player's folder or from the copy in browser storage. The loading
 * screen covers the canvas until the game says it is ready.
 */
async function start() {
    if (phase === "running" || phase === "starting") {
        // Over a running game, Enter is the way back to it.
        if (startDiv.classList.contains("over-game")) togglePage();
        return;
    }
    phase = "starting";
    // The menu-time line counts from Enter now: that is the wait the player sees.
    set_pick_time(performance.now());
    showLoading();
    startDiv.style.display = "none";
    startDiv.hidden = true;
    canvas.hidden = false;
    // The canvas is the window, so winit's canvas window has the right size from the start.
    fitCanvas();
    status.textContent = "";
    showMenu();
    // The start is a promise: the game paints each step on the loading screen between its
    // slow parts (`web::stage_painted`), and a refusal rejects it.
    await start_game(mission);
}

if (enterButton) {
    enterButton.addEventListener("click", () => {
        if (pickedFiles === null && phase === "ready") {
            startStored();
            return;
        }
        start().catch(fail);
    });
}

/**
 * Put the canvas in full screen, or leave it when the page is already there. The browser
 * only allows this from a real gesture, which the button and the F11 key provide; Escape
 * leaves full screen by itself.
 */
async function toggleFullscreen() {
    try {
        if (document.fullscreenElement) {
            await document.exitFullscreen();
        } else {
            await canvas.requestFullscreen();
        }
    } catch (err) {
        // A browser that refuses (no permission, no user gesture) says so; the game keeps
        // playing in the window.
        console.warn("osiris web: could not change full screen", err);
    }
}

if (fullscreenButton) {
    fullscreenButton.addEventListener("click", toggleFullscreen);
}

// F11 inside the page asks for full screen the same way the button does. The listener is on
// the document so it works wherever the keyboard focus is.
document.addEventListener("keydown", (event) => {
    if (event.key !== "F11" || canvas.hidden) return;
    event.preventDefault();
    toggleFullscreen();
});

/** Bring the start page back over the running game, or hide it again. */
function togglePage() {
    const showing = startDiv.classList.contains("over-game");
    if (showing) {
        startDiv.hidden = true;
        startDiv.classList.remove("over-game");
        startDiv.style.display = "none";
    } else {
        startDiv.hidden = false;
        startDiv.classList.add("over-game");
        startDiv.style.display = "flex";
        showMenu();
    }
    if (pageButton) pageButton.textContent = showing ? "Page" : "Back to game";
}

if (pageButton) {
    pageButton.addEventListener("click", togglePage);
}

// ── The Saves panel: list, download, delete and import the saved games ──

const savesButton = document.getElementById("saves-button");
const savesPanel = document.getElementById("saves");
const savesRows = document.getElementById("saves-rows");
const savesStatus = document.getElementById("saves-status");
const savesClose = document.getElementById("saves-close");
const importInput = document.getElementById("import");

/** The message of whatever was thrown: a wasm error is a string, not an `Error`. */
function errorText(err) {
    return err && err.message ? err.message : String(err);
}

/** A line of feedback in the panel. */
function savesSay(text) {
    if (savesStatus) savesStatus.textContent = text;
}

/** One text cell of a save's row. */
function cell(row, text) {
    const td = document.createElement("td");
    td.textContent = text;
    row.appendChild(td);
    return td;
}

/** One button cell of a save's row. */
function buttonCell(row, label, className, onClick) {
    const td = document.createElement("td");
    const button = document.createElement("button");
    button.type = "button";
    button.className = className;
    button.textContent = label;
    button.addEventListener("click", onClick);
    td.appendChild(button);
    row.appendChild(td);
    return button;
}

/** Download one save: its bytes out of the game's own store, handed to the browser. */
function downloadSave(entry) {
    try {
        const bytes = read_save(entry.path);
        download(new Blob([bytes]), entry.name);
        savesSay("Downloaded " + entry.name + " (" + formatSize(bytes.length) + ")");
    } catch (err) {
        console.error("osiris web: downloading " + entry.path + " failed", err);
        savesSay("Could not download " + entry.name + ": " + errorText(err));
    }
}

/** Delete one save, after asking: the game's own Load Saved Game list drops it too. */
async function deleteSave(entry) {
    if (!confirm("Delete " + entry.name + "? This cannot be undone.")) return;
    try {
        delete_save(entry.path);
        // The panel lists the game's store, not IndexedDB, but the write has to land before
        // the smoke run compares the two.
        await osirisStore.idle();
        await fillSaves();
        savesSay("Deleted " + entry.name);
    } catch (err) {
        console.error("osiris web: deleting " + entry.path + " failed", err);
        savesSay("Could not delete " + entry.name + ": " + errorText(err));
    }
}

/**
 * Fill the panel's rows: the list from the game's store (`list_saves`), the dates from
 * browser storage, where each `/user` write keeps its time.
 */
async function fillSaves() {
    if (!savesRows) return;
    savesRows.textContent = "";
    let entries = [];
    try {
        entries = JSON.parse(list_saves());
    } catch (err) {
        console.error("osiris web: the save list is not JSON", err);
        savesSay("Could not read the list of saves: " + errorText(err));
        return;
    }
    let dates = {};
    try {
        dates = await osirisStore.dates();
    } catch (err) {
        // Without usable storage the saves still list; they just show no date.
        console.warn("osiris web: the save times could not be read", err);
    }
    for (const entry of entries) {
        const row = document.createElement("tr");
        row.dataset.path = entry.path;
        cell(row, entry.family || "—");
        cell(row, entry.name);
        cell(row, formatSize(entry.size));
        cell(row, formatDate(dates[entry.path]));
        buttonCell(row, "Download", "save-download", () => downloadSave(entry));
        buttonCell(row, "Delete", "save-delete", () => deleteSave(entry));
        savesRows.appendChild(row);
    }
    if (savesPanel) savesPanel.classList.toggle("empty", entries.length === 0);
    if (entries.length === 0) {
        // The panel's own empty line says it; the status line stays free for feedback.
        savesSay("");
    } else {
        savesSay(entries.length === 1 ? "1 save" : entries.length + " saves");
    }
}

/** Open the panel and fill it, on every open: the game may have saved since last time. */
async function openSaves() {
    if (!savesPanel) return;
    savesPanel.hidden = false;
    await fillSaves();
}

function closeSaves() {
    if (savesPanel) savesPanel.hidden = true;
}

if (savesButton) {
    savesButton.addEventListener("click", openSaves);
}
if (openSavesButton) {
    openSavesButton.addEventListener("click", openSaves);
}
// Escape closes the saves manager, as it closes a window in the game.
document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && savesPanel && !savesPanel.hidden) {
        event.preventDefault();
        closeSaves();
    }
});
if (savesClose) {
    savesClose.addEventListener("click", closeSaves);
}

// An imported save goes in through `write_save`, the same `/user` write path a save made
// by the game takes, so browser storage keeps it and Load Saved Game lists it.
if (importInput) {
    importInput.addEventListener("change", async () => {
        const file = importInput.files && importInput.files[0];
        if (!file) return;
        const name = saveName(file.name);
        if (name === null) {
            savesSay(file.name + " is not a plain file name; choose an .osiris file");
            importInput.value = "";
            return;
        }
        if (tooBig(file.size)) {
            savesSay(file.name + " is " + formatSize(file.size) + "; the page imports up to 20 MB");
            importInput.value = "";
            return;
        }
        try {
            const bytes = new Uint8Array(await file.arrayBuffer());
            write_save(name, bytes);
            await osirisStore.idle();
            await fillSaves();
            savesSay("Imported " + name + " (" + formatSize(bytes.length) + ")");
        } catch (err) {
            console.error("osiris web: importing " + name + " failed", err);
            savesSay("Could not import " + name + ": " + errorText(err));
        }
        importInput.value = "";
    });
}

/** Put the start screen back and say what went wrong, leaving the page usable. */
function fail(err) {
    console.error(err);
    hideLoading();
    phase = countGameFiles() > 0 ? "ready" : "choose";
    showMenu();
    startDiv.hidden = false;
    startDiv.style.display = "flex";
    startDiv.classList.remove("over-game");
    if (controls) controls.hidden = true;
    canvas.hidden = true;
    status.textContent = "Error: " + (err && err.message ? err.message : err);
}

/** Offer the "Forget game files" button, which only makes sense once a copy exists. */
function showForget() {
    if (forgetButton) forgetButton.hidden = false;
}

// The game files the last load copied into browser storage: mount them and start, so the
// player never sees the picker twice for the same install.
let storedFiles = 0;
if (!missionInvalid) {
    bootSay("Looking for game files kept in this browser...", null);
    let seen = 0;
    try {
        storedFiles = await restoreGameFiles((path, file) => {
            registerGameFile("/" + path, file);
            mount_lazy(path, file.size);
            seen += 1;
            if (seen % 100 === 0) bootSay("Opening the game files kept in this browser: " + seen, null);
        });
    } catch (err) {
        console.warn("osiris web: reading the game files from browser storage failed", err);
    }
}
if (storedFiles > 0) {
    console.log("osiris web: game files restored from browser storage (" + storedFiles + " files)");
    // The player picks what happens next: Enter the game with these files, or another folder.
    phase = "ready";
    sayFound(storedFiles, totalGameBytes(), "kept in this browser");
    showForget();
}
// The page is ready: the boot line gives way to the menu.
if (boot) boot.hidden = true;
showMenu();
if (phase === "ready" && enterButton) enterButton.focus();

// A stored copy the game cannot use must never leave the player stuck on it: Enter on such a
// copy forgets it and asks for the folder again.
async function startStored() {
    try {
        await start();
    } catch (err) {
        console.warn("osiris web: the stored game files cannot start the game, forgetting them", err);
        await forgetGameFiles();
        fail(err);
        phase = "choose";
        showMenu();
        if (found) found.textContent = "";
        status.textContent =
            "The game files kept in the browser cannot start the game. Choose your Pharaoh folder again.";
    }
}

if (forgetButton) {
    forgetButton.addEventListener("click", async () => {
        forgetButton.disabled = true;
        status.textContent = "Forgetting the game files...";
        await forgetGameFiles();
        // A deliberate reload, not a crash: the next load has no report to offer.
        crash.close();
        location.reload();
    });
}

// A window change resizes the canvas the same way the start did; winit's resize observer
// turns the new CSS size into a `Resized` event, and the game resizes its surface with it.
window.addEventListener("resize", () => {
    if (!canvas.hidden) fitCanvas();
});

// Leaving full screen has the browser lay the page out again, and winit puts back the
// windowed size it remembered, so the canvas is fitted to the window once more.
document.addEventListener("fullscreenchange", () => {
    if (canvas.hidden) return;
    // The page has not been laid out for the new screen size yet when this fires.
    requestAnimationFrame(() => {
        if (!canvas.hidden) fitCanvas();
    });
});

/**
 * Copy the picked game files into browser storage for the next load. Runs on its own
 * after the game has started, so it never holds the start up, and never fails it. It is
 * the one place left that reads the whole install, so the bar counts this copy.
 */
async function copyToStorage(files) {
    try {
        if ((await saveGameFiles(files, progress)) > 0) showForget();
    } catch (err) {
        console.warn("osiris web: keeping the game files in browser storage failed", err);
    }
}

async function loadFolder(list) {
    if (phase === "starting" || phase === "running") {
        // The game cannot be started twice in one page; a reload starts over.
        status.textContent = "The game is already running. Reload the page to use another folder.";
        return;
    }
    if (missionInvalid) {
        status.textContent = "mission must be a number";
        return;
    }

    // The game logs how long it took from here to its main menu, and the number is only
    // meaningful if the clock starts at the pick rather than at the page loading.
    set_pick_time(performance.now());

    // The game root is wherever inside the chosen folder `Data/Pharaoh_General.sg3` is,
    // so the player may pick the GOG folder or any folder above the game files.
    const root = findGameRoot(list);
    if (root === null) {
        console.log(
            "osiris web: no Data/Pharaoh_General.sg3 among " + list.length + " files, refusing the folder"
        );
        status.textContent = NO_DATA_MESSAGE;
        return;
    }
    const files = filesUnder(root, list);

    console.log(
        "osiris web: game root '" + (root || "(the chosen folder)") + "', reading " +
        files.length + " of " + list.length + " files"
    );

    const started = performance.now();

    // Nothing is read here. Each file stays where the browser already has it (a `File`
    // from the pick sits on disk) and the store is told only its path and size; the
    // game's read of that path copies just that file into wasm memory (`web/files.js`,
    // `web-lazy`), so the whole install is never in memory at once.
    // Everything under the root is mounted under /PharaohData, the folder `start_game`
    // looks for, so the game does not care how deep the root sat in the chosen folder.
    for (const entry of files) {
        const path = "PharaohData/" + entry.path;
        registerGameFile("/" + path, entry.file);
        mount_lazy(path, entry.file.size);
    }
    console.log(
        "osiris web: indexed " + countGameFiles() + " files (" +
        Math.round(totalGameBytes() / (1024 * 1024)) + " MB) in " +
        Math.round(performance.now() - started) + " ms"
    );

    // The files are known; the player enters the game with the big button. A pick is a
    // click, so the browser will let the game's audio play once it starts.
    pickedFiles = files;
    phase = "ready";
    status.textContent = "";
    sayFound(countGameFiles(), totalGameBytes(), "found in your Pharaoh folder");
    showMenu();
    if (enterButton) enterButton.focus();

    // Keep these files for the next visit. Not awaited: the copy runs file by file in the
    // background, its bar at the bottom of the page, and the game can start meanwhile.
    copyToStorage(files);
}

// Drag-and-drop handlers on the start div.
startDiv.addEventListener("dragover", e => {
    e.preventDefault();
    startDiv.classList.add("drag");
});

startDiv.addEventListener("dragleave", () => {
    startDiv.classList.remove("drag");
});

startDiv.addEventListener("drop", async e => {
    e.preventDefault();
    startDiv.classList.remove("drag");
    if (busy) return;
    busy = true;
    try {
        await loadFolder(await filesFromDrop(e.dataTransfer));
    } finally {
        busy = false;
    }
});

folderInput.addEventListener("change", async () => {
    const files = [...folderInput.files];
    if (files.length === 0) return;
    try {
        await loadFolder(filesFromInput(folderInput.files));
    } catch (err) {
        // A file the browser cannot read any more (the folder moved or was deleted while
        // the page was reading it) must say so in the status line, not sit there silently.
        console.error("osiris web: reading the chosen folder failed", err);
        status.textContent = "Error: " + err.message;
        startDiv.hidden = false;
        startDiv.style.display = "flex";
        startDiv.classList.remove("over-game");
        if (controls) controls.hidden = true;
    }
});
