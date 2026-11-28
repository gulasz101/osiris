//! The Nile flood must cover a floodplain farm: its ground turns to water, it stops
//! being a building on the map and its labor goes to nothing; a farmer who reaches it
//! while it is under water starts no work; and when the water has gone the farm is back
//! on dry ground (flood bug A, GUL-2317).
//!
//! The world is built here rather than read from the game: a river down column 0, the
//! floodplain across the rest of a 40x40 map, one floodplain farm and the work camp it
//! belongs to, with a synthetic farm definition. Running needs no game data at all, so
//! the tests report the same thing on the Mac and in CI.
//!
//! Each failing check prints the line the factory reads, `AC-1: FAIL <why>` or
//! `AC-2: FAIL <why>`, before it panics; `flood-farms-check.sh` turns that into the
//! acceptance criterion's report.

use osiris_formats::Scenario;
use osiris_formats::chunks::{GRID_SIZE, GRID_TILES};
use osiris_sim::buildings::{BuildingId, kind};
use osiris_sim::defs::BuildingDef;
use osiris_sim::farms::PEASANT;
use osiris_sim::figures::Travel;
use osiris_sim::floods::FloodState;
use osiris_sim::map::terrain;
use osiris_sim::time::TICKS_PER_DAY;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

const WIDTH: i32 = 40;
const HEIGHT: i32 = 40;
/// The river runs down this column; the floodplain is every column east of it.
const RIVER_X: i32 = 0;
/// The farm's type: a floodplain farm. The definition is made up in `defs`.
const FARM: u16 = kind::FARM_FIRST;
/// The type of the work camp the farmer belongs to.
const CAMP: u16 = kind::WORK_CAMP;
const FARM_X: i32 = 1;
const FARM_Y: i32 = 5;
const FARM_SIZE: i32 = 3;
/// A bare floodplain tile in the farm's own row (the row the flood reaches first), so
/// a test can see the water arrive without depending on how a farm is handled.
const ROW_TILE: (i32, i32) = (1, 12);
/// Ticks to wait for the flood: a pseudo-year is 9 800, and the water covers the farm
/// by about tick 500, so this is a generous bound.
const WAIT: usize = 4_000;
/// Days the farmer is watched on the flooded farm.
const WATCH_DAYS: usize = 5;

/// Prints the acceptance criterion's failing line, then fails the test.
fn fail(ac: &str, why: &str) -> ! {
    println!("{ac}: FAIL {why}");
    panic!("{ac}: {why}");
}

/// Prints `AC-n: FAIL` for every problem, in one line, or returns when there are none.
fn report(ac: &str, problems: Vec<String>) {
    if !problems.is_empty() {
        fail(ac, &problems.join("; "));
    }
}

/// The farm's definition, made up: 3x3 and flagged as a farm, which is all the flood
/// and farm code needs to know about it. The work camp is a 2x2 the farmer belongs to.
fn defs() -> Defs {
    let mut defs = Defs::default();
    defs.buildings = vec![None; CAMP as usize + 1];
    defs.buildings[FARM as usize] = Some(BuildingDef { id: FARM, key: "farm".into(), size: FARM_SIZE, flags: vec!["is_farm".into()], ..Default::default() });
    defs.buildings[CAMP as usize] = Some(BuildingDef { id: CAMP, key: "work_camp".into(), size: 2, ..Default::default() });
    defs
}

/// The `floodplain_settings` chunk the flood reads (36 bytes from version 147 on).
/// Season 0 starts the flood rising at cycle 14 of a 392-cycle pseudo-year, a
/// duration of 0 leaves the timing to the floodplain's width, and every quality is
/// full so the flood does reach the farm.
fn flood_settings() -> Vec<u8> {
    let mut bytes = vec![0u8; 36];
    bytes[8] = 100; // quality_initial
    bytes[20] = 100; // quality_current
    bytes[28] = 100; // quality_next
    bytes[32] = 100; // quality_last
    bytes
}

/// A river down column 0, floodplain over the rest of the map, one floodplain farm in
/// the flood's first row and the work camp the farmer comes from. The disasters are
/// switched off so the only thing that changes a test's farm is the flood.
fn floodplain_world() -> (World, BuildingId) {
    let mut scenario = Scenario::default();
    scenario.info.width = WIDTH;
    scenario.info.height = HEIGHT;
    scenario.info.start_year = -3000;
    scenario.info.initial_funds = 10_000;
    scenario.terrain = vec![0; GRID_TILES];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * GRID_SIZE as i32 + x) as usize;
            scenario.terrain[i] = if x == RIVER_X { terrain::WATER } else { terrain::FLOODPLAIN };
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

    let mut world = World::new(&scenario, Arc::new(defs()), Arc::new(Balance::default()));
    world.start(&scenario);
    world.rules.fire = false;
    world.rules.collapse = false;
    world.rules.disasters = false;
    world.rules.disease = false;

    let farm = world.create_building(FARM, FARM_X, FARM_Y);
    world.create_building(CAMP, 10, 20);
    (world, farm)
}

/// Every tile of the farm's footprint.
fn farm_tiles() -> impl Iterator<Item = (i32, i32)> {
    (FARM_Y..FARM_Y + FARM_SIZE).flat_map(|y| (FARM_X..FARM_X + FARM_SIZE).map(move |x| (x, y)))
}

/// The camp the farmer comes from.
fn camp(world: &World) -> BuildingId {
    world.map.building.at_or(10, 20, 0)
}

/// Days of peasant labor a farm has left; 0 when the farm is no longer a building.
fn labor_days(world: &World, farm: BuildingId) -> i32 {
    world.buildings.get(farm).map_or(0, |b| b.labor_days)
}

/// The farm's workers; 0 when the farm is no longer a building.
fn farm_workers(world: &World, farm: BuildingId) -> i32 {
    world.buildings.get(farm).map_or(0, |b| b.workers)
}

/// Whether the flood has put every tile of the farm's footprint under water.
fn farm_covered(world: &World) -> bool {
    farm_tiles().all(|(x, y)| world.map.terrain_is(x, y, terrain::WATER))
}

/// Ticks until the flood has covered the whole farm footprint, or fails the AC: a flood
/// that never covers the farm is the bug this work order is about.
fn wait_until_covered(world: &mut World, ac: &str) {
    for _ in 0..WAIT {
        if farm_covered(world) {
            return;
        }
        world.tick();
    }
    let dry: Vec<String> = farm_tiles()
        .filter(|&(x, y)| !world.map.terrain_is(x, y, terrain::WATER))
        .map(|(x, y)| format!("{x},{y}"))
        .collect();
    fail(ac, &format!("the flood never covered the farm at {FARM_X},{FARM_Y} within {WAIT} ticks; still dry: {}", dry.join(" ")));
}

/// Ticks until the water has reached the farm's row, or fails the AC.
fn wait_until_the_row_is_flooded(world: &mut World, ac: &str) {
    for _ in 0..WAIT {
        if world.map.terrain_is(ROW_TILE.0, ROW_TILE.1, terrain::WATER) {
            return;
        }
        world.tick();
    }
    fail(ac, &format!("the flood never reached the floodplain row {} within {WAIT} ticks", ROW_TILE.1));
}

/// AC-1: the flood reaching the farm leaves water on its tiles, takes it off the map
/// (its tiles no longer built on, no building owning them) and its labor at nothing.
#[test]
fn flood_covers_a_floodplain_farm() {
    let (mut world, farm) = floodplain_world();
    // The farm is under a peasant's care when the water arrives, as it would be in a
    // played city.
    if let Some(b) = world.buildings.get_mut(farm) {
        b.labor_days = 96;
        b.workers = 2;
    }
    wait_until_covered(&mut world, "AC-1");

    let mut problems = Vec::new();
    for (x, y) in farm_tiles() {
        if !world.map.terrain_is(x, y, terrain::WATER) {
            problems.push(format!("tile {x},{y} of the farm is not water"));
        }
        if world.map.terrain_is(x, y, terrain::BUILDING) {
            problems.push(format!("tile {x},{y} is still marked as built on"));
        }
        let owner = world.map.building.at_or(x, y, 0);
        if owner != 0 {
            problems.push(format!("tile {x},{y} still belongs to building {owner}"));
        }
    }
    let days = labor_days(&world, farm);
    if days != 0 {
        problems.push(format!("the flooded farm still has {days} days of labor"));
    }
    let workers = farm_workers(&world, farm);
    if workers != 0 {
        problems.push(format!("the flooded farm still has {workers} workers"));
    }
    report("AC-1", problems);
}

/// AC-2: a farmer who reaches a flooded farm starts no work on it.
#[test]
fn a_farmer_who_reaches_a_flooded_farm_starts_no_work() {
    let (mut world, farm) = floodplain_world();
    let home = camp(&world);
    if let Some(b) = world.buildings.get_mut(farm) {
        b.labor_days = 0;
        b.workers = 0;
    }
    wait_until_the_row_is_flooded(&mut world, "AC-2");

    // A peasant of the work camp arrives on the farm while the water is there.
    let farmer = world.figures.spawn(PEASANT, FARM_X, FARM_Y, Travel::Land);
    if let Some(f) = world.figures.get_mut(farmer) {
        f.home = home;
        f.target = farm;
        // Action 1 is a peasant going to tend a floodplain farm.
        f.action = 1;
        f.destination = Some((FARM_X, FARM_Y));
    }

    for day in 1..=WATCH_DAYS {
        for _ in 0..TICKS_PER_DAY {
            world.tick();
            let (days, workers) = (labor_days(&world, farm), farm_workers(&world, farm));
            if days != 0 || workers != 0 {
                fail("AC-2", &format!("a farmer who reached the flooded farm started its work on day {day}: {days} days of labor, {workers} workers"));
            }
        }
    }
}

/// AC-2: once the water has gone the farm is back on its dry floodplain ground, with
/// its labor at nothing.
#[test]
fn a_flooded_farm_comes_back_when_the_water_goes() {
    let (mut world, farm) = floodplain_world();
    if let Some(b) = world.buildings.get_mut(farm) {
        b.labor_days = 96;
        b.workers = 2;
    }
    wait_until_covered(&mut world, "AC-2");

    // The flood contracts and the year's water is gone: the land dries and the flood
    // season ends.
    let mut dried = false;
    for _ in 0..WAIT {
        world.tick();
        if world.flood_state() == FloodState::Farmable && !farm_tiles().any(|(x, y)| world.map.terrain_is(x, y, terrain::WATER)) {
            dried = true;
            break;
        }
    }
    if !dried {
        fail("AC-2", &format!("the flood never dried off the farm at {FARM_X},{FARM_Y} within {WAIT} ticks of covering it"));
    }

    let Some(back) = world.buildings.iter().find(|b| b.kind == FARM && b.x == FARM_X && b.y == FARM_Y).map(|b| b.id) else {
        fail("AC-2", &format!("the farm did not come back after the water went: no farm stands at {FARM_X},{FARM_Y}"));
    };
    let mut problems = Vec::new();
    if world.map.building.at_or(FARM_X, FARM_Y, 0) != back {
        problems.push("the farm that came back is not a building on the map".to_string());
    }
    if !world.map.terrain_is(FARM_X, FARM_Y, terrain::FLOODPLAIN) {
        problems.push("the farm that came back is not on floodplain ground".to_string());
    }
    if world.map.terrain_is(FARM_X, FARM_Y, terrain::WATER) {
        problems.push("the farm that came back is standing in water".to_string());
    }
    let days = labor_days(&world, back);
    if days != 0 {
        problems.push(format!("the farm that came back has {days} days of labor"));
    }
    let workers = farm_workers(&world, back);
    if workers != 0 {
        problems.push(format!("the farm that came back has {workers} workers"));
    }
    report("AC-2", problems);
}
