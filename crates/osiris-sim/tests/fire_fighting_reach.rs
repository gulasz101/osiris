//! Fire fighting reach, the two gaps GUL-2271 left (fire bug A, part 2): a fireman
//! reaches a burning ruin that has no road touching it, a fireman walking home stops
//! for a fire on his way, and after a fire he is back on the road.
//!
//! The city is laid out here rather than read from the game: a flat 80x80 grid of road
//! with a firehouse on it, a patch of open land around the ruin off the road, and the
//! firemen placed by hand. Running needs no game data at all, so the tests report the
//! same thing on any machine.
//!
//! Each failing check prints the line the factory reads, `AC-n: FAIL <why>`, before it
//! panics; `fire-fighting-reach-check.sh` turns that into the acceptance criterion's
//! report.

use osiris_formats::Scenario;
use osiris_formats::chunks::GRID_TILES;
use osiris_sim::buildings::{BuildingId, kind};
use osiris_sim::figures::Travel;
use osiris_sim::map::terrain;
use osiris_sim::services::figure_kind::FIREMAN;
use osiris_sim::time::TICKS_PER_DAY;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

const WIDTH: i32 = 80;
const HEIGHT: i32 = 80;
/// The state a roamer walks his rounds in. `services::action` is private to the crate,
/// whose constants these are.
const ROAMING: u16 = 1;
/// The state a roamer walks home in.
const RETURNING: u16 = 2;
/// Days a fire may burn before firemen must have put it out.
const DAYS: usize = 8;
/// The firehouse, on the road row.
const HOME_X: i32 = 30;
const HOME_Y: i32 = 10;
/// The ruin off the road: its eight neighbours are open land, so the nearest road is
/// two tiles away and it has no road access of its own.
const OFF_ROAD_RUIN: (i32, i32) = (45, 12);

/// Prints the acceptance criterion's failing line, then fails the test.
fn fail(ac: &str, why: &str) -> ! {
    println!("{ac}: FAIL {why}");
    panic!("{ac}: {why}");
}

/// A flat city of open road, with a firehouse at (30, 10) and a 3x3 patch of open land
/// at (44..=46, 11..=13) around the off-road ruin. The tests add the ruins and the
/// firemen they need.
fn city() -> World {
    let mut scenario = Scenario::default();
    scenario.info.width = WIDTH;
    scenario.info.height = HEIGHT;
    scenario.info.start_offset = 0;
    scenario.info.start_year = -3000;
    scenario.info.initial_funds = 1_000_000;
    scenario.terrain = vec![terrain::ROAD; GRID_TILES];
    scenario.images = vec![0; GRID_TILES];
    scenario.edges = vec![0; GRID_TILES];
    scenario.bitfields = vec![0; GRID_TILES];
    scenario.random = vec![0; GRID_TILES];
    scenario.elevation = vec![0; GRID_TILES];
    scenario.soil_fertility = vec![0; GRID_TILES];
    scenario.vegetation_growth = vec![0; GRID_TILES];
    scenario.moisture = vec![0; GRID_TILES];
    let mut world = World::new(&scenario, Arc::new(Defs::default()), Arc::new(Balance::default()));
    world.start(&scenario);
    world.rules.fire = true;
    // Open land around the off-road ruin, so no road touches it and the nearest road
    // is two tiles away.
    for y in 11..=13 {
        for x in 44..=46 {
            world.map.terrain.set(x, y, 0);
        }
    }
    let firehouse = world.create_building(kind::FIREHOUSE, HOME_X, HOME_Y);
    if let Some(b) = world.buildings.get_mut(firehouse) {
        b.workers = 3;
    }
    world
}

fn firehouse(world: &World) -> BuildingId {
    world.map.building.at_or(HOME_X, HOME_Y, 0)
}

/// A burning ruin a few days old, as a fire leaves behind.
fn burning_ruin(world: &mut World, x: i32, y: i32) -> BuildingId {
    let id = world.create_building(kind::BURNING_RUIN, x, y);
    if let Some(ruin) = world.buildings.get_mut(id) {
        ruin.progress = 1;
    }
    id
}

/// Still a burning ruin at `(x, y)`?
fn still_burning(world: &World, x: i32, y: i32) -> bool {
    let id = world.map.building.at_or(x, y, 0);
    id != 0 && world.buildings.get(id).is_some_and(|b| b.kind == kind::BURNING_RUIN)
}

/// A fireman on his rounds, belonging to the firehouse.
fn fireman(world: &mut World, x: i32, y: i32) -> u32 {
    let home = firehouse(world);
    let id = world.figures.spawn(FIREMAN, x, y, Travel::Roads);
    if let Some(f) = world.figures.get_mut(id) {
        f.home = home;
        f.action = ROAMING;
        f.roam_left = 100_000;
    }
    id
}

/// Ticks `days` game days one tick at a time.
fn run_days(world: &mut World, days: usize) {
    for _ in 0..days * TICKS_PER_DAY as usize {
        world.tick();
    }
}

/// AC-1: a fireman puts out a ruin whose nearest road is two tiles away.
#[test]
fn fireman_reaches_a_ruin_two_tiles_from_the_road() {
    let mut world = city();
    fireman(&mut world, 42, 10);
    // Open land at (45, 11) between the ruin and the road at y = 10: the ruin has no
    // road access, and a fireman must walk off the road to it.
    let (rx, ry) = OFF_ROAD_RUIN;
    burning_ruin(&mut world, rx, ry);
    for _ in 0..DAYS {
        run_days(&mut world, 1);
        if !still_burning(&world, rx, ry) {
            return;
        }
    }
    fail("AC-1", &format!("the ruin at {rx},{ry} two tiles from the road was still burning after {DAYS} days"));
}

/// AC-2: a fireman walking home stops for a fire he passes and puts it out.
#[test]
fn returning_fireman_goes_to_a_fire() {
    let mut world = city();
    let home = firehouse(&world);
    let id = world.figures.spawn(FIREMAN, 50, 10, Travel::Roads);
    {
        let f = world.figures.get_mut(id).expect("fireman");
        f.home = home;
        f.action = RETURNING;
        f.roam_left = 0;
    }
    // Walking home west along the road.
    let map = &world.map;
    let f = world.figures.get_mut(id).expect("fireman");
    if !f.go_to(map, (HOME_X + 1, HOME_Y)) {
        fail("AC-2", "the fireman walking home from 50,10 found no road route to the firehouse");
    }
    // On the road, between him at x = 50 and the firehouse at x = 30.
    burning_ruin(&mut world, 40, 11);
    for _ in 0..DAYS {
        run_days(&mut world, 1);
        if !still_burning(&world, 40, 11) {
            return;
        }
    }
    fail("AC-2", &format!("the fireman walking home left the ruin at 40,11 burning after {DAYS} days"));
}

/// AC-3: after a fire the fireman is back on road travel and on his rounds again.
#[test]
fn fireman_back_on_roads_after_a_fire() {
    let mut world = city();
    let id = fireman(&mut world, 42, 10);
    let (rx, ry) = OFF_ROAD_RUIN;
    burning_ruin(&mut world, rx, ry);
    let mut out_after = None;
    for day in 1..=DAYS {
        run_days(&mut world, 1);
        if !still_burning(&world, rx, ry) {
            out_after = Some(day);
            break;
        }
    }
    let Some(day) = out_after else {
        fail("AC-3", &format!("the fireman did not put out the ruin at {rx},{ry} in {DAYS} days, so his travel after a fire was never seen"));
    };
    let Some(f) = world.figures.get(id).filter(|f| !f.dead) else {
        fail("AC-3", &format!("the fireman vanished on day {day}, right after putting out the ruin at {rx},{ry}"));
    };
    if f.travel != Travel::Roads {
        fail("AC-3", &format!("after the fire on day {day} the fireman travels {:?}, not back on the roads", f.travel));
    }
    if f.action != ROAMING && f.action != RETURNING {
        fail("AC-3", &format!("after the fire on day {day} the fireman's action is {}, neither roaming nor returning", f.action));
    }
}
