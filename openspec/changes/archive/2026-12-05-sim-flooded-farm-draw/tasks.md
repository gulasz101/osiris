# sim-flooded-farm-draw: tasks

The fix landed on the branch `gul-2715-factory-osiris-a-flooded-floodplain-far` before this change
was written up (PR #11); each box below names the check that was run when it was ticked.

## 1. A flooded farm draws water only

- [x] 1.1 `crates/osiris-sim/src/farms.rs` `crop_overlays`: return an empty vector when the building
      is `submerged` or any of its tiles is flooded, before the crop animation is looked up, so no
      crop overlay is drawn over the water.
      Check: `sh crates/osiris-sim/tests/flooded-farm-check.sh AC-1` covers the flooded farm.
- [x] 1.2 The farmer goes with the crops: `submerge_farm` in `crates/osiris-sim/src/floods.rs` has
      already set `workers = 0` and spent the labor, so `farm_worker` returns none while the farm is
      under the water.
      Check: `sh crates/osiris-sim/tests/flooded-farm-check.sh AC-1` covers the missing farmer.
- [x] 1.3 The farm and its drawing come back after the flood: the building stays in the world out of
      sight, and once every tile is dry again `crop_overlays` returns the nine crop tiles of the
      farm.
      Check: `sh crates/osiris-sim/tests/flooded-farm-check.sh AC-1` covers the dry farm before and
      after the flood.

## 2. The gate

- [x] 2.1 The whole gate, `sh scripts/check.sh`, ends with `CHECK OK`, which runs the flooded farm
      check above and the older flood farm check.
      Check: `sh scripts/check.sh | tail -3` prints `CHECK OK`.
