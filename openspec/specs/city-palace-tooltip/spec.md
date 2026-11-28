# city-palace-tooltip Specification

## Purpose
The city stats tooltip: resting the mouse on a village, town or city palace shows the city's
unemployment and its four ratings beside the cursor, as the original game does.

## Requirements

### Requirement: Resting the mouse on a palace shows the city stats
When the mouse rests on a tile of a village, town or city palace in the plain city view, the game
SHALL show a tooltip with the city's unemployment and its culture, prosperity, monument and
kingdom ratings, drawn with the game's own labels from text group 68 items 135-139. The box SHALL
sit beside the mouse as the original places it. Any other tile SHALL show no tooltip, and the sim
SHALL answer with the city's stats on every palace tile and on no other tile.

#### Scenario: a palace tile gives the five stats
- GIVEN a village, town or city palace stands on the map and the city has unemployment 7 and
  ratings 21, 34, 5 and 48
- WHEN the sim is asked for the stats of any tile the palace stands on
- THEN it answers with `Some` holding those five values
- AND the tooltip's rows read "7%", "21", "34", "5", "48" beside the game's five labels

#### Scenario: any other tile gives none
- GIVEN a well stands at (14, 12) and the rest of the map is bare land
- WHEN the sim is asked for the stats of the well's tile, an empty tile, or a tile off the map
- THEN it answers `None` and does not panic

#### Scenario: the box sits beside the mouse as the original places it
- GIVEN the mouse at (100, 300) on a 1024x768 screen and a five-row tooltip
- WHEN the box is placed
- THEN it is at (120, 268) and is 220 wide and 80 high
- AND a mouse at (800, 100) puts the box at (560, 110)
