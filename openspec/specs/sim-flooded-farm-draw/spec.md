# sim-flooded-farm-draw Specification

## Purpose
Keep a floodplain farm honest while the Nile covers it. The flood hides the farm's ground, so the
farm draws the water alone: no crop overlays and no farmer over the flood, and the crops and the
farmer return when the water goes down and the land is dry again.

## Requirements

### Requirement: A flooded floodplain farm draws no crops and no farmer
While the flood covers any tile of a floodplain farm, the farm SHALL draw no crop overlays and
SHALL report no farm worker, so the water is all the player sees over its ground. Once the water has
left every tile of the farm the crop overlays and the farmer SHALL come back, provided the farm is
still staffed and its crop has grown.

#### Scenario: the flood reaches the farm
- GIVEN a staffed floodplain farm on the floodplain, with its crop growing
- WHEN the flood rises over any tile of the farm's ground
- THEN the farm shows no crop overlays
- AND no farmer is drawn on it

#### Scenario: the water goes down again
- GIVEN a floodplain farm the flood has covered
- WHEN the water leaves every tile of the farm's ground
- THEN the farm is still on the map and still the same building
- AND its crop overlays and its farmer are drawn again

#### Scenario: a farm the flood never reaches
- GIVEN a staffed floodplain farm the water does not cover
- THEN it draws its crop overlays and its farmer as it did before the flood
