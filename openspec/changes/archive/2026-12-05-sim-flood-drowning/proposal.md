# sim-flood-drowning: the flood drowns every walker it catches

## Why
When the Nile flood rises over the floodplain it covers the road tiles too, and walkers caught on
them used to sail on through the water as if they were boats. Flood bug A (GUL-2714) fixed the last
of those: a cart pusher, who travels by the economy's route code instead of the roamer code, walked
his cart across the flood as well. The rule in the original is simple and applies to everyone: the
water drowns the walker it catches, and the city loses a person with him.

## What changes
- `crates/osiris-sim/src/city.rs`: `update_cart` (cart pusher, storage yard cart) runs only when
  `drown_in_flood` says the figure is still alive, so the flood kills carts like any other walker.
- A walker the water covers for its second tick is dead: his route is cleared, he stops moving and
  is never drawn again, and `take_one_person` removes him from his house's population.
- A walker on dry land or on a working ferry crossing keeps its `wet` count at zero and lives.

## What does not change
- Any other game rule: the flood itself, the ferry crossing and the population count are untouched.
- The rendering: a drowned walker is simply gone, no boat sprite is drawn for him.
