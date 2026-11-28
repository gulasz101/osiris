# city-palace-tooltip: resting the mouse on a palace shows the city stats

## Why
Wojtek's bug report, 2026-11-28 (GUL-2316): in the original Pharaoh, when the mouse rests on a
village, town or city palace, a small box shows the city's basic stats. Osiris showed nothing:
the only tooltip it had was the sidebar button one (`crates/osiris-app/src/sidebar.rs`
`draw_tooltip`), and nothing read the building under the mouse for a tooltip.

The numbers already exist in the sim: `World::unemployment` and the four `World::ratings`
values (culture, prosperity, monument, kingdom). The labels are the game's own text, group 68
items 135-139. The layout and the 150 ms rest come from Akhenaten (`src/scripts/building/palace.js`,
`src/graphics/elements/tooltip.cpp`), the reference port of the original.

## What changes
- `crates/osiris-sim/src/palace.rs`: plain `CityStats` data and a read-only
  `World::palace_stats_at(x, y)` that answers on every tile of a village, town or city palace
  and nowhere else. No new state, no save change, replays stay valid.
- `crates/osiris-app/src/palace_tooltip.rs`: the five rows from text group 68 items 135-139, the
  box placement beside the mouse as the original does it, and the drawing call. Pure functions of
  plain inputs, kept apart from the drawing call for a later move to Bevy.
- `crates/osiris-app/src/game.rs`: the game remembers the building under the mouse and when the
  mouse came to rest on it, and draws the tooltip after 150 ms, only while no window, menu or
  overlay covers the city.
- Four unit tests for the rows and the placement in `palace_tooltip.rs`.

## What does not change
- Game rules (`osiris-sim` behaviour). No save-format change.
- Any other tooltip, and what a click on a palace does (the information window stays as it is).
- Mouse-help settings and tooltips on any other building.
