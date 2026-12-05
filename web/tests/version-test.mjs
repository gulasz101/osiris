// Unit test for the version stamp: the name scripts/web-version.sh makes in a throwaway
// git repo, the page markup that shows it, and the fill-in in web/version-ui.js.
// No browser, no network, no game data. Run with `node web/tests/version-test.mjs`.

import { spawnSync } from "node:child_process";
import {
    copyFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const repo = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

let failures = 0;

function check(name, actual, expected) {
    const a = JSON.stringify(actual);
    const e = JSON.stringify(expected);
    if (a !== e) {
        console.error("FAIL: " + name + ": got " + a + ", want " + e);
        failures += 1;
    }
}

function checkMatch(name, actual, pattern) {
    if (typeof actual !== "string" || !pattern.test(actual)) {
        console.error("FAIL: " + name + ": got " + JSON.stringify(actual) + ", want " + pattern);
        failures += 1;
    }
}

function checkTrue(name, ok, detail) {
    if (!ok) {
        console.error("FAIL: " + name + (detail ? ": " + detail : ""));
        failures += 1;
    }
}

// ── The name scripts/web-version.sh makes ───────────────────────────
//
// The script reads the tags and Cargo.toml of the repository it sits in, so the test copies
// it into a fresh temp repo with one commit and a minimal Cargo.toml. Every git call gets
// its own identity: the host's git config is not a fixture.

function git(cwd, args) {
    const r = spawnSync(
        "git",
        [
            "-c", "user.name=Version Test",
            "-c", "user.email=version-test@example.com",
            "-c", "commit.gpgsign=false",
            ...args,
        ],
        { cwd, encoding: "utf8" },
    );
    if (r.status !== 0) {
        throw new Error("git " + args.join(" ") + " failed: " + (r.stderr || "").trim());
    }
    return (r.stdout || "").trim();
}

function runVersion(cwd) {
    const r = spawnSync("sh", ["scripts/web-version.sh"], { cwd, encoding: "utf8" });
    let js = null;
    try {
        js = readFileSync(join(cwd, "web", "version.js"), "utf8");
    } catch {
        js = null;
    }
    return {
        status: r.status,
        stdout: (r.stdout || "").trim(),
        stderr: (r.stderr || "").trim(),
        js,
    };
}

// Checks one run of the script: it exits 0, prints the wanted name, and writes the same
// name into web/version.js.
function checkVersion(label, cwd, expected) {
    const r = runVersion(cwd);
    checkTrue(
        label + ": exit 0",
        r.status === 0,
        "exit " + r.status + (r.stderr ? " (" + r.stderr + ")" : ""),
    );
    if (expected instanceof RegExp) {
        checkMatch(label + ": stdout", r.stdout, expected);
    } else {
        check(label + ": stdout", r.stdout, expected);
    }
    checkTrue(label + ": web/version.js written", r.js !== null, "no web/version.js in the repo");
    if (r.js !== null) {
        checkTrue(
            label + ": web/version.js names the build",
            r.js.includes('globalThis.osirisVersion = "' + r.stdout + '";'),
            'want globalThis.osirisVersion = "' + r.stdout + '";',
        );
    }
}

const versionScript = join(repo, "scripts", "web-version.sh");
if (!existsSync(versionScript)) {
    console.error("FAIL: scripts/web-version.sh does not exist");
    failures += 1;
} else {
    const tmp = mkdtempSync(join(tmpdir(), "osiris-version-"));
    try {
        mkdirSync(join(tmp, "scripts"));
        mkdirSync(join(tmp, "web"));
        copyFileSync(versionScript, join(tmp, "scripts", "web-version.sh"));
        writeFileSync(join(tmp, "Cargo.toml"), '[workspace.package]\nversion = "0.1.17"\n');
        git(tmp, ["init", "-q"]);
        git(tmp, ["add", "."]);
        git(tmp, ["commit", "-q", "-m", "first"]);

        checkVersion("no tag", tmp, /^0\.1\.17\+[0-9a-f]{7}$/);

        git(tmp, ["tag", "-a", "v2026.12.1", "-m", "the first release"]);
        checkVersion("release tag", tmp, "v2026.12.1");

        writeFileSync(join(tmp, "later.txt"), "one more commit\n");
        git(tmp, ["add", "."]);
        git(tmp, ["commit", "-q", "-m", "after the release"]);
        checkVersion("after the release", tmp, /^v2026\.12\.1-1-g[0-9a-f]{7}$/);

        writeFileSync(join(tmp, "later2.txt"), "an upstream-style tag, newer commit\n");
        git(tmp, ["add", "."]);
        git(tmp, ["commit", "-q", "-m", "newer than the upstream-style tag"]);
        git(tmp, ["tag", "-a", "v0.1.99", "-m", "not one of ours"]);
        checkVersion("only v20* tags count", tmp, /^v2026\.12\.1-2-g[0-9a-f]{7}$/);
    } catch (e) {
        console.error("FAIL: the throwaway version repo: " + (e && e.message ? e.message : e));
        failures += 1;
    } finally {
        rmSync(tmp, { recursive: true, force: true });
    }
}

// ── The page markup ────────────────────────────────────────────────

let html = "";
try {
    html = readFileSync(join(repo, "web", "index.html"), "utf8");
} catch (e) {
    console.error("FAIL: read web/index.html: " + e.message);
    failures += 1;
}

// The slice of the page from one element's opening tag to the next named one.
function section(from, to) {
    const a = html.indexOf(from);
    if (a < 0) return "";
    const b = html.indexOf(to, a + from.length);
    return b < 0 ? html.slice(a) : html.slice(a, b);
}

const versionTag = '<script src="version.js"></script>';
checkTrue("index.html loads version.js as a classic script", html.includes(versionTag), "missing " + versionTag);
checkTrue(
    "index.html loads version.js before main.js",
    html.indexOf(versionTag) >= 0 && html.indexOf('src="main.js"') > html.indexOf(versionTag),
    "version.js must come before main.js",
);

const start = section('id="start"', 'id="loading"');
const loading = section('id="loading"', 'id="controls"');
const controls = section('id="controls"', 'id="progress"');

checkTrue('the title screen shows the version', start.includes('id="version-title"'), 'no id="version-title" in #start');
checkTrue('the loading screen shows the version', loading.includes('id="version-loading"'), 'no id="version-loading" in #loading');
checkTrue('the in-game bar shows the version', controls.includes('id="version-game"'), 'no id="version-game" in #controls');
checkTrue(
    "the title screen links the changelog",
    start.includes('href="https://github.com/gulasz101/osiris/releases"'),
    "no releases link in #start",
);

// ── The fill-in ────────────────────────────────────────────────────

function fakeDoc() {
    const element = () => ({ textContent: null });
    const ids = {
        "version-title": element(),
        "version-loading": element(),
        "version-game": element(),
    };
    return { ids, doc: { getElementById: (id) => ids[id] ?? null } };
}

let showVersion = null;
try {
    ({ showVersion } = await import("../version-ui.js"));
} catch (e) {
    const why = e && e.code === "ERR_MODULE_NOT_FOUND" ? "web/version-ui.js is missing" : (e && e.message ? e.message : e);
    console.error("FAIL: " + why);
    failures += 1;
}

if (showVersion !== null) {
    const named = fakeDoc();
    showVersion(named.doc, "v2026.12.1-1-gabc1234");
    check("title screen text", named.ids["version-title"].textContent, "Version v2026.12.1-1-gabc1234");
    check("loading screen text", named.ids["version-loading"].textContent, "Version v2026.12.1-1-gabc1234");
    check("in-game bar text", named.ids["version-game"].textContent, "Version v2026.12.1-1-gabc1234");

    const missing = fakeDoc();
    showVersion(missing.doc, undefined);
    check("a page with no version.js says dev", missing.ids["version-title"].textContent, "Version dev");
    check("the loading screen falls back too", missing.ids["version-loading"].textContent, "Version dev");
    check("the in-game bar falls back too", missing.ids["version-game"].textContent, "Version dev");
}

if (failures > 0) {
    console.error("version test: " + failures + " failure" + (failures === 1 ? "" : "s"));
    process.exit(1);
}
console.log("version test: OK");
