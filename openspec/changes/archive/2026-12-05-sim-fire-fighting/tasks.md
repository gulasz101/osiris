# sim-fire-fighting: tasks

The fixes landed across branches `gul-2271-...` (PR #4), `gul-2547-...` (PR #9) and
`gul-2788-...` (PR #17) before this change was written up; each box below names the check that was
run when it was ticked.

## 1. The fireman reaches the fire

- [x] 1.1 `crates/osiris-sim/src/maintenance.rs` `fire_within`: a fireman is sent to the nearest
      burning ruin within `FIRE_REACH` (25 tiles) of his firehouse that no other fireman has
      claimed, walking to the nearest road within `FIRE_ROAD_REACH` (2 tiles) of the ruin, so a ruin
      with no road touching it still goes out.
      Check: `sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-1` passes.
- [x] 1.2 `crates/osiris-sim/src/services.rs`: a fireman on his rounds and one walking home both
      stop for a burning ruin they are sent to, and after the fire he is back on road travel and on
      his rounds.
      Check: `sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-2` and
      `sh crates/osiris-sim/tests/fire-fighting-reach-check.sh AC-3` pass.

## 2. He stands at the fire and sprays it

- [x] 2.1 `crates/osiris-sim/src/services.rs`: `action::AT_FIRE` (4) and `AT_FIRE_TICKS` (50);
      `start_spraying` turns the fireman toward the ruin (`figures::direction_to`), clears his
      route, sets the counter and plays the `effects::FIRE` splash as he starts.
      Check: `sh crates/osiris-sim/tests/fireman-at-fire-check.sh AC-1` covers the stance, the
      facing and the splash.
- [x] 2.2 `spray_fire` counts the fifty ticks down with the fireman standing still and only then
      calls `extinguish`, which leaves rubble without its own splash; the ruin was still burning
      the whole time he sprayed and is gone within a day of his leaving.
      Check: `sh crates/osiris-sim/tests/fireman-at-fire-check.sh AC-1` covers the burning ruin and
      the silent rubble.
- [x] 2.3 `fireman_anim(state)` returns `fight_fire` while he sprays and `walk` otherwise, and
      `crates/osiris-app/src/game.rs` draws a fireman with it, one frame a tick in the direction he
      faces.
      Check: `sh crates/osiris-sim/tests/fireman-at-fire-check.sh AC-1` covers the animation.

## 3. The gate

- [x] 3.1 The whole gate, `sh scripts/check.sh`, ends with `CHECK OK`, which runs the three fire
      checks above with the rest of the suite.
      Check: `sh scripts/check.sh | tail -3` prints `CHECK OK`.
