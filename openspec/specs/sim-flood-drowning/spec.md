# sim-flood-drowning Specification

## Purpose
Keep the Nile flood lethal to every walker it covers. A walker the water catches on the floodplain
drowns, leaves the city and takes a person out of his house, instead of sailing on across the water
as a boat; the ferry crossing and dry land stay safe to walk on, so the flood closes the floodplain
without closing the city.

## Requirements

### Requirement: The flood drowns every walker it catches
A walker standing on a tile the Nile flood covers SHALL drown within two game days: his route
SHALL be cleared, he SHALL stop moving, he SHALL never be drawn, and one person SHALL be taken out
of the house he belonged to. The rule SHALL hold for cart pushers and storage yard carts, which
travel by the economy's route code rather than the roamer code, as well as for every other walker.
A walker on dry land, or on a working ferry crossing, SHALL stay dry and live through the flood.

#### Scenario: a cart pusher caught on the floodplain
- GIVEN a cart pusher with his cart on a floodplain road tile
- WHEN the flood rises over that tile and stays for two ticks
- THEN the cart pusher is dead, his route cleared and his cart stopped
- AND his house's population has lost one person
- AND no boat is drawn for him

#### Scenario: a walker caught and then out of the water again
- GIVEN a service walker on a floodplain road tile the water covers for one tick
- WHEN he steps onto a dry tile before the water covers him a second time
- THEN he is alive and walks on, and the city's population is unchanged

#### Scenario: the ferry crossing during the flood
- GIVEN a road that crosses the river at a working ferry crossing, with a walker and a cart on it
- WHEN the flood rises around the crossing
- THEN both stay alive and keep to their route
- AND the city's population is unchanged
