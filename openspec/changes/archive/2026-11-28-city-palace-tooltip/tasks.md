# city-palace-tooltip: tasks

## 1. The sim's answer

- [x] 1.1 Add `crates/osiris-sim/src/palace.rs` with `CityStats` (`unemployment`, `culture`,
      `prosperity`, `monument`, `kingdom`) and `World::palace_stats_at(x, y)`: `Some` with the
      city's figures on a tile of a `kind::PALACES` building, `None` on any other tile or off the
      map. Declare `pub mod palace;` in `crates/osiris-sim/src/lib.rs`.
      Check: `sh crates/osiris-sim/tests/palace-stats-check.sh AC-1` prints `AC-1: PASS`.

## 2. The tooltip in the app

- [x] 2.1 Add `crates/osiris-app/src/palace_tooltip.rs`: `rows` reads text group 68 items 135-139
      and writes `N%` for unemployment and plain numbers for the four ratings; `place` puts a
      220-wide box beside the mouse as the original does; `draw` calls `panel::tooltip_box` and
      `font::draw_tooltip_text`. Declare `mod palace_tooltip;` in `crates/osiris-app/src/main.rs`.
      Check: `sh crates/osiris-sim/tests/palace-stats-check.sh AC-2` prints `AC-2: PASS`.
- [x] 2.2 In `crates/osiris-app/src/game.rs`, remember the building under the mouse and the
      instant the mouse came to rest on it, and in `draw_overlay` after the sidebar tooltip draw
      the city stats when the mouse has rested 150 ms on a palace and no window or menu covers
      the city.
      Check: `cargo test --workspace` passes.

## 3. The gate

- [x] 3.1 `scripts/openspec validate --all --strict` passes and `scripts/check.sh` ends with
      `CHECK OK`.
