# sim-flooded-farm-draw: a flooded farm draws no crops and no farmer

## Why
The flood covers floodplain farms for part of the year, and in the original the water is all the
player sees there: the farm's own drawing returns before it reaches the crops and the workers. Osiris
kept drawing nine "stick" crop overlays over the water, so a farm under the flood looked like a dry
field growing sticks in the middle of the river. Flood bug B (GUL-2715) fixed the draw.

## What changes
- `crates/osiris-sim/src/farms.rs` `crop_overlays`: a farm whose own ground is under water
  (`submerged`, or any of its tiles flooded) returns no overlays at all.
- A submerged farm's labor is spent and its workers are set to zero by `submerge_farm`, so
  `farm_worker` returns none and the farmer is not drawn with the crops.
- When the flood recedes the farm is on the map again, and its crops and farmer come back if it is
  staffed and the crop has grown.

## What does not change
- The flood itself, the farm's growth and its harvest: only what the farm draws during the flood.
- A farm on dry land or on meadow ground: its crops and farmer are drawn as before.
