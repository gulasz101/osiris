// The build's name on the page, from `globalThis.osirisVersion`, which scripts/web-version.sh
// writes into web/version.js before main.js loads. A page served without that file (a dev
// checkout opened straight from disk) says "dev" instead of nothing, so the line is always
// there and always tells the player which build they run.

export const CHANGELOG_URL = "https://github.com/gulasz101/osiris/releases";

const SLOTS = ["version-title", "version-loading", "version-game"];

// Fill the version line on the title screen, the loading screen and the in-game bar. An
// element a page version does not carry is skipped, so an old page still works.
export function showVersion(doc, version) {
    const text = "Version " + (version || "dev");
    for (const id of SLOTS) {
        const element = doc.getElementById(id);
        if (element) element.textContent = text;
    }
}
