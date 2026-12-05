# sim-flood-drowning: tasks

The fix landed on the branch `gul-2714-factory-osiris-walkers-caught-on-the-flood` before this
change was written up (PR #12); each box below names the check that was run when it was ticked.

## 1. The flood drowns the walker it catches

- [x] 1.1 `crates/osiris-sim/src/city.rs`: the cart branch calls `drown_in_flood(fid)` first and
      runs `update_cart(fid)` only when that returns false, so a cart pusher or storage yard cart
      the water covers dies instead of continuing his route across the flood.
      Check: `sh crates/osiris-sim/tests/flood-drowning-every-walker-check.sh AC-1` passes.
- [x] 1.2 A walker on a working ferry crossing or on dry land stays dry: `drown_in_flood` resets
      `wet` to zero and returns false, so the crossing is still safe to use during the flood.
      Check: `sh crates/osiris-sim/tests/flood-drowning-every-walker-check.sh AC-1` covers the
      ferry lane and the dry road.
- [x] 1.3 A drowned walker is gone: his route is cleared, `moving` and `dead` are set, and
      `take_one_person(home)` removes one person from the house he belonged to (a wild beast or a
      predator is not counted).
      Check: `sh crates/osiris-sim/tests/flood-drowning-check.sh AC-1` and
      `sh crates/osiris-sim/tests/flood-drowning-check.sh AC-2` pass.

## 2. The gate

- [x] 2.1 The whole gate, `sh scripts/check.sh`, ends with `CHECK OK`, which runs both flood
      drowning checks above.
      Check: `sh scripts/check.sh | tail -3` prints `CHECK OK`.
