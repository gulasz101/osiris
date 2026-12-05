# sim-fire-fighting: the fireman walks to the fire and sprays it out

## Why
Three fire bugs are closed by one behaviour. Fire bug A (GUL-2271, GUL-2547) left firemen unable to
reach a ruin that had no road touching it, and made them ignore a fire they passed on the way home.
Fire bug C (GUL-2788, a re-file of GUL-2716) had the fireman put the fire out the instant he arrived,
without ever standing at it and spraying, so the player never saw the fight. The original
(`figure_fireman.cpp`) walks him to the nearest road beside the ruin, turns him to face it and
leaves him there in `ACTION_5_FIREMAN_AT_FIRE` for fifty ticks, showing one full `fight_fire`
animation, before the ruin comes down.

## What changes
- `crates/osiris-sim/src/maintenance.rs`: `fire_within` picks the nearest burning ruin within
  `FIRE_REACH` (25 tiles) of the firehouse that no other fireman is already going to, with the road
  tile within `FIRE_ROAD_REACH` (2 tiles) of the ruin to walk to. `extinguish` turns the ruin into
  rubble silently; the splash is no longer played as the rubble appears.
- `crates/osiris-sim/src/services.rs`: a new `AT_FIRE` action (4) with `AT_FIRE_TICKS` (50);
  `start_spraying` faces the ruin, plays the `effects::FIRE` splash and stops the fireman there, and
  `spray_fire` counts the ticks down and only then extinguishes and sends him home on road travel.
  `fireman_anim(state)` names the animation: `fight_fire` at the fire, `walk` otherwise.
- `crates/osiris-app/src/game.rs`: a fireman is drawn with the `fight_fire` animation while he
  sprays, and with the ordinary `walk` on his rounds and on his way to the fire.

## What does not change
- A fire nobody can reach: past a firehouse's 25 tiles, with no road within 2 tiles, or already
  claimed by another fireman, it keeps burning and turns to rubble on its own as before.
- Clear Land still refuses to remove a burning ruin (fire bug B).
