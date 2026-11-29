//! The Nile flood must drown the walkers it catches: one standing on a tile the water
//! covers dies within two game days and takes a person out of the city's population,
//! while walkers on dry land and on a working ferry crossing live through the flood
//! (flood bug B, GUL-2318).
//!
//! The world is built here rather than read from the game: a river down one column,
//! four floodplain columns east of it, a road along one row from the dry west bank,
//! across the ferry and the floodplain, to the dry land east, and the firehouse the
//! walkers belong to on the dry bank. Running needs no game data at all, so the tests
//! report the same thing on the Mac and in CI.
//!
//! Each failing check prints the line the factory reads, `AC-1: FAIL <why>` or
//! `AC-2: FAIL <why>`, before it panics; `flood-drowning-check.sh` turns that into the
//! acceptance criterion's report.

use osiris_formats::chunks::{GRID_SIZE, GRID_TILES};
use osiris_formats::Scenario;
use osiris_sim::buildings::{kind, BuildingId};
use osiris_sim::figures::{FigureId, Travel};
use osiris_sim::map::terrain;
use osiris_sim::services::figure_kind::FIREMAN;
use osiris_sim::time::TICKS_PER_DAY;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

const WIDTH: i32 = 40;
const HEIGHT: i32 = 40;
/// The river runs down this column, with dry land on both sides of it.
const RIVER_X: i32 = 5;
/// The floodplain: four columns on the river's east bank, so four rows for the flood
/// to fill.
const FLOODPLAIN_FIRST: i32 = 6;
const FLOODPLAIN_LAST: i32 = 9;
/// The one road: east-west along this row, from the dry west bank across the ferry and
/// the floodplain to the dry land east.
const ROAD_Y: i32 = 8;
/// The easternmost floodplain road tile: the tile the walkers under test are put on,
/// the first the water reaches, and the one a walker can always leave eastwards.
const WATER_EDGE: (i32, i32) = (FLOODPLAIN_LAST, ROAD_Y);
/// A road tile on dry land well east of the floodplain.
const DRY_ROAD: (i32, i32) = (20, ROAD_Y);
/// The river where the road crosses it: a ferry crossing, which is road for people on
/// foot, so nobody drowns there.
const FERRY_LANE: (i32, i32) = (RIVER_X, ROAD_Y);
/// The firehouse the walker belongs to, on the dry west bank beside the road.
const HOME: (i32, i32) = (2, 7);
/// How many people the population check's city counts, the walker among them.
const PEOPLE: i32 = 10;
/// The action of a service walker on its rounds (`services::action::ROAMING`, whose
/// module is private to the crate).
const ROAMING: u16 = 1;
/// Ticks to wait for the flood to reach the floodplain edge: the water covers it well
/// inside this, and a flood that never arrives fails the check.
const WAIT: usize = 4_000;
/// Days a walker must survive the flood when it is not in the water.
const WATCH_DAYS: usize = 5;
/// Days a walker caught by the water has to drown in.
const DROWN_DAYS: usize = 2;

/// Prints the acceptance criterion's failing line, then fails the test.
fn fail(ac: &str, why: &str) -> ! {
    println!("{ac}: FAIL {why}");
    panic!("{ac}: {why}");
}

/// The `floodplain_settings` chunk the flood reads (36 bytes from version 147 on).
/// Season 0 starts the flood rising at cycle 14 of a 392-cycle pseudo-year, a duration
/// of 0 leaves the timing to the floodplain's width, and every quality is full so the
/// flood does reach every row of the floodplain.
fn flood_settings() -> Vec<u8> {
    let mut bytes = vec![0u8; 36];
    bytes[8] = 100; // quality_initial
    bytes[20] = 100; // quality_current
    bytes[28] = 100; // quality_next
    bytes[32] = 100; // quality_last
    bytes
}

/// A river down `RIVER_X` with the ferry's crossing marked where the road meets it, a
/// four-column floodplain on its east bank, one road along `ROAD_Y` from the dry west
/// bank to the dry land east, and the firehouse the walkers belong to. The disasters
/// are switched off so the only thing that touches a walker is the flood.
fn floodplain_world() -> World {
    let mut scenario = Scenario::default();
    scenario.info.width = WIDTH;
    scenario.info.height = HEIGHT;
    scenario.info.start_year = -3000;
    scenario.info.initial_funds = 100_000;
    scenario.terrain = vec![0; GRID_TILES];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * GRID_SIZE as i32 + x) as usize;
            let road = if y == ROAD_Y { terrain::ROAD } else { 0 };
            scenario.terrain[i] = if x == RIVER_X {
                // The river, with the ferry crossing marked on it: road over water for
                // people on foot, so a walker can cross without getting wet.
                terrain::WATER | road
            } else if (FLOODPLAIN_FIRST..=FLOODPLAIN_LAST).contains(&x) {
                terrain::FLOODPLAIN | road
            } else {
                road
            };
        }
    }
    scenario.images = vec![0; GRID_TILES];
    scenario.edges = vec![0; GRID_TILES];
    scenario.bitfields = vec![0; GRID_TILES];
    scenario.random = vec![0; GRID_TILES];
    scenario.elevation = vec![0; GRID_TILES];
    scenario.soil_fertility = vec![0; GRID_TILES];
    scenario.vegetation_growth = vec![0; GRID_TILES];
    scenario.moisture = vec![0; GRID_TILES];
    scenario.floodplain_settings = flood_settings();

    let mut world = World::new(
        &scenario,
        Arc::new(Defs::default()),
        Arc::new(Balance::default()),
    );
    world.start(&scenario);
    world.rules.fire = false;
    world.rules.collapse = false;
    world.rules.disasters = false;
    world.rules.disease = false;

    world.create_building(kind::FIREHOUSE, HOME.0, HOME.1);
    world
}

/// The firehouse a walker belongs to.
fn firehouse(world: &World) -> BuildingId {
    world.map.building.at_or(HOME.0, HOME.1, 0)
}

/// A service walker (a fireman on his rounds) placed at `at`. He stands where he is put:
/// his speed is zero, so his legs never carry him out of the water before the flood is
/// there, and the flood reaches him where the test can watch it. He still walks his
/// rounds every tick as far as the simulation is concerned, so the walker code does
/// handle him each tick.
fn walker(world: &mut World, at: (i32, i32)) -> FigureId {
    let home = firehouse(world);
    let id = world.figures.spawn(FIREMAN, at.0, at.1, Travel::Roads);
    if let Some(f) = world.figures.get_mut(id) {
        f.home = home;
        f.action = ROAMING;
        f.roam_left = 1_000_000;
        f.speed = 0;
    }
    id
}

/// Whether the figure is still in the city: neither removed nor marked dead.
fn alive(world: &World, id: FigureId) -> bool {
    world.figures.get(id).is_some_and(|f| !f.dead)
}

/// A walker is in the water when the flood's water is on the tile he stands on.
fn under_water(world: &World, id: FigureId) -> bool {
    world
        .figures
        .get(id)
        .is_some_and(|f| world.map.terrain_is(f.x, f.y, terrain::WATER))
}

/// Ticks until the flood is on the tile the walker stands on, or fails the AC.
fn wait_until_the_flood_covers_the_walker(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..WAIT {
        if !alive(world, id) {
            fail(
                ac,
                "the walker died before the flood reached its tile, so nothing drowned it",
            );
        }
        if under_water(world, id) {
            return;
        }
        world.tick();
    }
    let at = world.figures.get(id).map(|f| (f.x, f.y));
    fail(
        ac,
        &format!("the flood never covered the walker at {at:?} within {WAIT} ticks"),
    );
}

/// Ticks until the flood is up on the floodplain's eastern edge, or fails the AC: a
/// flood that never arrives cannot test anything.
fn wait_until_the_flood_is_up(world: &mut World, ac: &str) {
    for _ in 0..WAIT {
        if world
            .map
            .terrain_is(WATER_EDGE.0, WATER_EDGE.1, terrain::WATER)
        {
            return;
        }
        world.tick();
    }
    fail(
        ac,
        &format!(
            "the flood never reached the floodplain edge at {WATER_EDGE:?} within {WAIT} ticks"
        ),
    );
}

/// The walker dies within `DROWN_DAYS` game days of being under water, or fails the AC.
fn drown_within_two_days(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..DROWN_DAYS * TICKS_PER_DAY as usize {
        if !alive(world, id) {
            return;
        }
        world.tick();
    }
    let at = world.figures.get(id).map(|f| (f.x, f.y));
    if alive(world, id) {
        fail(ac, &format!("the walker standing in the flood at {at:?} was still alive {DROWN_DAYS} game days later"));
    }
}

/// The walker is alive after `WATCH_DAYS` game days of flood, or fails the AC.
fn lives_through_the_flood(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..WATCH_DAYS * TICKS_PER_DAY as usize {
        if !alive(world, id) {
            fail(ac, "a walker out of the water died while the flood was up");
        }
        world.tick();
    }
    if !alive(world, id) {
        fail(ac, "a walker out of the water died while the flood was up");
    }
}

/// AC-1: a walker standing on a tile the flood covers dies within two game days.
#[test]
fn a_walker_on_a_flooded_tile_drowns() {
    let mut world = floodplain_world();
    let id = walker(&mut world, WATER_EDGE);
    wait_until_the_flood_covers_the_walker(&mut world, id, "AC-1");
    drown_within_two_days(&mut world, id, "AC-1");
}

/// AC-2: a walker on dry land lives through the flood.
#[test]
fn a_walker_on_dry_land_lives() {
    let mut world = floodplain_world();
    let id = walker(&mut world, DRY_ROAD);
    wait_until_the_flood_is_up(&mut world, "AC-2");
    lives_through_the_flood(&mut world, id, "AC-2");
}

/// AC-2: a walker on a ferry crossing lives through the flood: the crossing is road,
/// not open water, and the flood must not drown people who are on it.
#[test]
fn a_walker_on_a_ferry_lane_lives() {
    let mut world = floodplain_world();
    let id = walker(&mut world, FERRY_LANE);
    wait_until_the_flood_is_up(&mut world, "AC-2");
    lives_through_the_flood(&mut world, id, "AC-2");
}

/// AC-2: a drowned walker takes exactly one person out of the city's population.
#[test]
fn a_drowned_walker_takes_one_person_from_the_population() {
    let mut world = floodplain_world();
    world.population = PEOPLE;
    world.census.add(&world.rng, PEOPLE);
    let id = walker(&mut world, WATER_EDGE);
    wait_until_the_flood_covers_the_walker(&mut world, id, "AC-2");
    let before = world.population;
    if before != PEOPLE {
        fail(
            "AC-2",
            &format!("the city counted {before} people before the walker drowned, not {PEOPLE}"),
        );
    }
    let mut ticks = 0;
    while alive(&world, id) {
        if ticks >= DROWN_DAYS * TICKS_PER_DAY as usize {
            fail("AC-2", &format!("the walker standing in the flood at {WATER_EDGE:?} never drowned, so nobody was taken from the population"));
        }
        world.tick();
        ticks += 1;
    }
    let lost = before - world.population;
    if lost != 1 {
        fail(
            "AC-2",
            &format!(
                "drowning one walker took {lost} of {before} people from the population, not 1"
            ),
        );
    }
}
