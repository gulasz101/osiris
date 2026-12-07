# web-crash-report Specification

## Purpose

Give the player something to send when the page freezes, dies or panics: a small record the page
keeps while it plays, handed back after the next load as a text file, so a browser-only failure can
be read and fixed without a debugger attached.

## Requirements

### Requirement: The page keeps a crash report the player can download
While the game plays, the page SHALL keep a record of the visit in its own storage: the last 3000
log lines, each starting with the milliseconds since the visit started, the game state at a
heartbeat every 2 seconds, and the panic when there was one. On the next load, a record that was
still running, or that recorded a panic, SHALL be offered as an `osiris-crash-<time>.txt`
download; a record closed on purpose SHALL offer nothing.

#### Scenario: a panic while the game plays
- GIVEN the game runs in the page and a panic comes out of the wasm, or any other uncaught script error
- WHEN the player loads the page again
- THEN `osiris-crash-<time>.txt` is offered as a download
- AND the report holds the panic message and the last log lines, each with its time

#### Scenario: the page dies without a clean exit
- GIVEN a visit ended in a freeze or a closed tab, so the record still said it was running
- WHEN the next load starts
- THEN the report of that visit is offered as `osiris-crash-<time>.txt`
- AND the report holds the game state from the last heartbeat

#### Scenario: the state the heartbeat keeps
- GIVEN the game runs in the page
- WHEN a heartbeat is written
- THEN its state holds the game's current screen, the mission number and the wasm memory size in bytes
- AND it holds the JS heap size when the browser gives one

#### Scenario: the screen and mission the game was on
- GIVEN the player started city 4 from the menu
- WHEN the page freezes
- THEN the report's state says `stage: "city"`, `mission: 4` and a `wasmBytes` number

#### Scenario: the game was closed on purpose
- GIVEN the game was closed cleanly on `pagehide` and the record says so
- WHEN the next load starts
- THEN no report is offered
