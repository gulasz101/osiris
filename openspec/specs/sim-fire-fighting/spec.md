# sim-fire-fighting Specification

## Purpose
Make a fire in the city something the player can watch being fought. A fireman leaves his firehouse,
walks to the nearest road beside the burning ruin and stands there spraying water until the fire is
out, then goes back on his rounds; a fire that no fireman can reach keeps burning until it has burnt
itself out.

## Requirements

### Requirement: A fireman walks to the fire and sprays it out
A fireman SHALL go to the nearest burning ruin within `FIRE_REACH` (25 tiles) of his firehouse that
no other fireman has claimed, walking to the nearest road within `FIRE_ROAD_REACH` (2 tiles) of it.
On arrival he SHALL face the ruin and spray it in `AT_FIRE` for `AT_FIRE_TICKS` (50) ticks, showing
the `fight_fire` animation; the `effects::FIRE` splash SHALL play as he starts, the ruin SHALL go
out as he leaves it, leaving rubble silently, and he SHALL go back on his rounds.

#### Scenario: a fire beside the road
- GIVEN a burning ruin within its firehouse's reach and a fireman on his rounds
- WHEN the fireman is sent to the fire and reaches the road beside it
- THEN he faces the ruin and stands in `AT_FIRE` for fifty ticks without moving
- AND the `fight_fire` animation is drawn while he sprays, and the ordinary `walk` on his way there
- AND the splash plays as he starts spraying, and nothing plays when the ruin becomes rubble
- AND the ruin is gone within a day of his leaving, and he walks home on the roads

#### Scenario: a fire the fireman has to walk to off the road
- GIVEN a burning ruin whose nearest road is two tiles away
- WHEN a fireman is sent to it
- THEN he walks to that road, sprays the fire from there and puts it out

#### Scenario: a fire he passes on his way home
- GIVEN a fireman walking home from a fire, and another burning ruin he passes
- WHEN the ruin is within his firehouse's reach
- THEN he stops for it, sprays it and puts it out
- AND then he goes back on his rounds

### Requirement: A fire out of a fireman's reach keeps burning
A burning ruin that no fireman can be sent to SHALL keep burning: one farther than `FIRE_REACH`
(25 tiles) from every firehouse, one with no road within `FIRE_ROAD_REACH` (2 tiles) of it, and one
another fireman is already going to SHALL all be left alone. A ruin left burning SHALL smoulder on
and turn to rubble when it has burnt out, as it did before.

#### Scenario: a fire past the firehouse's reach
- GIVEN a burning ruin more than twenty-five tiles from every firehouse
- WHEN the days pass and firemen go about their rounds
- THEN no fireman is sent to it
- AND the ruin is still burning while it is young, and turns to rubble when it has burnt out

#### Scenario: a fire another fireman already has
- GIVEN two firemen of the same firehouse and one burning ruin in reach
- WHEN the ruin is assigned to the first fireman
- THEN the second fireman is not sent to the same ruin
- AND the ruin still goes out, by the fireman who went to it
