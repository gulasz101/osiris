//! Hovering a village, town or city palace shows the city stats tooltip, as in the
//! original: the sim answers with the city's unemployment and its four ratings on
//! every tile the palace stands on, and with nothing on any other tile.
//!
//! The contract these tests pin, for the change `city-palace-tooltip`:
//!
//! - `World::palace_stats_at(x, y)` returns `Some(CityStats { .. })` with
//!   `self.unemployment` and the four `self.ratings` values while the building on
//!   `(x, y)` is a `kind::PALACES` palace, and `None` on any other tile.
//! - Off-map tiles return `None` and do not panic.
//!
//! The tests build a synthetic 40x40 world from `Defs::default()`, `Balance::default()`
//! and a blank `Scenario`, so they need no game data and give the same result on the
//! Mac and in CI.

use osiris_formats::Scenario;
use osiris_formats::chunks::GRID_TILES;
use osiris_sim::buildings::kind;
use osiris_sim::palace::CityStats;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

/// A flat 40x40 map of bare land (terrain 0) with 10 000 deben and every disaster
/// switched off, so the only change in a test is the one the test makes itself.
fn flat_world() -> World {
    let mut scenario = Scenario::default();
    scenario.info.width = 40;
    scenario.info.height = 40;
    scenario.info.initial_funds = 10_000;
    scenario.images = vec![0; GRID_TILES];
    scenario.edges = vec![0; GRID_TILES];
    scenario.terrain = vec![0; GRID_TILES];
    scenario.bitfields = vec![0; GRID_TILES];
    scenario.random = vec![0; GRID_TILES];
    scenario.elevation = vec![0; GRID_TILES];
    scenario.soil_fertility = vec![0; GRID_TILES];
    scenario.vegetation_growth = vec![0; GRID_TILES];
    scenario.moisture = vec![0; GRID_TILES];

    let mut world = World::new(&scenario, Arc::new(Defs::default()), Arc::new(Balance::default()));
    world.start(&scenario);
    world.rules.fire = false;
    world.rules.collapse = false;
    world.rules.disasters = false;
    world.rules.floods = false;
    world.rules.disease = false;
    world
}

/// Every tile of every palace size gives the city's five stats: a village, town and
/// city palace all stand on more than one tile, and none of their tiles is skipped.
#[test]
fn each_palace_tile_gives_the_city_stats() {
    let expected = CityStats { unemployment: 7, culture: 21, prosperity: 34, monument: 5, kingdom: 48 };
    for &k in &kind::PALACES {
        let mut world = flat_world();
        world.unemployment = 7;
        world.ratings.culture = 21;
        world.ratings.prosperity = 34;
        world.ratings.monument = 5;
        world.ratings.kingdom = 48;
        let id = world.create_building(k, 10, 10);

        let mut tiles = 0;
        for y in 0..40 {
            for x in 0..40 {
                let on_palace = world.map.building.at_or(x, y, 0) == id;
                let stats = world.palace_stats_at(x, y);
                if on_palace {
                    tiles += 1;
                    assert_eq!(
                        stats,
                        Some(expected),
                        "palace kind {k} tile ({x}, {y}) should give the city stats"
                    );
                } else {
                    assert_eq!(stats, None, "palace kind {k}: empty tile ({x}, {y}) gave stats");
                }
            }
        }
        assert!(tiles > 0, "palace kind {k} stands on no tile after create_building");
    }
}

/// Anything that is not a palace gives nothing, and neither do tiles off the map.
#[test]
fn other_tiles_give_no_stats() {
    let mut world = flat_world();
    let well = world.create_building(kind::WELL, 14, 12);
    assert_eq!(world.map.building.at_or(14, 12, 0), well, "the fixture well should stand at (14, 12)");

    assert_eq!(world.palace_stats_at(14, 12), None, "a well tile should give no city stats");
    assert_eq!(world.palace_stats_at(30, 30), None, "empty land should give no city stats");
    assert_eq!(world.palace_stats_at(-1, 5), None, "a tile off the west edge should give no city stats");
    assert_eq!(world.palace_stats_at(500, 500), None, "a tile far off the map should give no city stats");
}
