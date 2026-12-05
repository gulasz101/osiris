//! The Nile flood must drown every walker it catches, cart pushers included: a cart
//! pusher standing on a tile the water covers dies within two game days, while a cart
//! pusher on dry land and one on a working ferry crossing live through the flood
//! (flood bug A, GUL-2714).
//!
//! This is the cart pusher's half of the flood-drowning story. `flood_drowning.rs`
//! covers a service walker (flood bug B); a cart pusher is handled by the economy's
//! cart code instead of the roamer code, which is why it can be missed.
//!
//! The world is built here rather than read from the game: a river down one column,
//! four floodplain columns east of it, a road along one row from the dry west bank,
//! across the ferry and the floodplain, to the dry land east, and the granary the cart
//! belongs to on the dry bank. Running needs no game data at all, so the tests report
//! the same thing on the Mac and in CI.
//!
//! Each failing check prints the line the factory reads, `AC-1: FAIL <why>`, before it
//! panics; `flood-drowning-every-walker-check.sh` turns that into the acceptance
//! criterion's report.

use osiris_formats::chunks::{GRID_SIZE, GRID_TILES};
use osiris_formats::Scenario;
use osiris_sim::buildings::{kind, BuildingId};
use osiris_sim::economy::{action, resource, CART_PUSHER};
use osiris_sim::figures::{FigureId, Travel};
use osiris_sim::map::terrain;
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
/// The easternmost floodplain road tile: the tile the cart under test is put on, and
/// one the flood always covers.
const WATER_EDGE: (i32, i32) = (FLOODPLAIN_LAST, ROAD_Y);
/// A road tile on dry land well east of the floodplain.
const DRY_ROAD: (i32, i32) = (20, ROAD_Y);
/// The river where the road crosses it: a ferry crossing, which is road for people on
/// foot and carts, so nobody drowns there.
const FERRY_LANE: (i32, i32) = (RIVER_X, ROAD_Y);
/// The granary the cart belongs to, on the dry west bank beside the road.
const HOME: (i32, i32) = (1, 5);
/// Ticks to wait for the flood to reach the floodplain edge: the water covers it well
/// inside this, and a flood that never arrives fails the check.
const WAIT: usize = 4_000;
/// Days a cart must survive the flood when it is not in the water.
const WATCH_DAYS: usize = 5;
/// Days a cart caught by the water has to drown in.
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
/// bank to the dry land east, and the granary the cart belongs to. The disasters are
/// switched off so the only thing that touches a walker is the flood.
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
                // The river, with the working ferry crossing where the road meets it:
                // road and ferry route over water, which carries a walker dry.
                if y == ROAD_Y {
                    terrain::WATER | terrain::ROAD | terrain::FERRY_ROUTE
                } else {
                    terrain::WATER
                }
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

    world.create_building(kind::GRANARY, HOME.0, HOME.1);
    world
}

/// The granary a cart belongs to.
fn granary(world: &World) -> BuildingId {
    world.map.building.at_or(HOME.0, HOME.1, 0)
}

/// A cart pusher from the granary, placed at `at`. It stands where it is put: its speed
/// is zero, so its legs never carry it out of the water before the flood is there, and
/// the flood reaches it where the test can watch it. It still goes through the economy's
/// cart update every tick, which is the code the flood has to catch.
fn cart_pusher(world: &mut World, at: (i32, i32)) -> FigureId {
    let home = granary(world);
    let id = world
        .figures
        .spawn(CART_PUSHER, at.0, at.1, Travel::Roads);
    if let Some(f) = world.figures.get_mut(id) {
        f.home = home;
        f.cargo = resource::GRAIN;
        f.amount = 100;
        f.action = action::WAITING;
        f.speed = 0;
    }
    id
}

/// Whether the figure is still in the city: neither removed nor marked dead.
fn alive(world: &World, id: FigureId) -> bool {
    world.figures.get(id).is_some_and(|f| !f.dead)
}

/// A walker is in the water when the flood's water is on the tile it stands on.
fn under_water(world: &World, id: FigureId) -> bool {
    world
        .figures
        .get(id)
        .is_some_and(|f| world.map.terrain_is(f.x, f.y, terrain::WATER))
}

/// Ticks until the flood is on the tile the cart stands on, or fails the AC.
fn wait_until_the_flood_covers_the_cart(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..WAIT {
        if !alive(world, id) {
            fail(
                ac,
                "the cart pusher died before the flood reached its tile, so nothing drowned it",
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
        &format!("the flood never covered the cart pusher at {at:?} within {WAIT} ticks"),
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

/// The cart dies within `DROWN_DAYS` game days of being under water, or fails the AC.
fn drown_within_two_days(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..DROWN_DAYS * TICKS_PER_DAY as usize {
        if !alive(world, id) {
            return;
        }
        world.tick();
    }
    let at = world.figures.get(id).map(|f| (f.x, f.y));
    if alive(world, id) {
        fail(
            ac,
            &format!(
                "the cart pusher standing in the flood at {at:?} was still alive {DROWN_DAYS} game days later"
            ),
        );
    }
}

/// The cart is alive after `WATCH_DAYS` game days of flood, or fails the AC.
fn lives_through_the_flood(world: &mut World, id: FigureId, ac: &str) {
    for _ in 0..WATCH_DAYS * TICKS_PER_DAY as usize {
        if !alive(world, id) {
            fail(
                ac,
                "a cart pusher out of the water died while the flood was up",
            );
        }
        world.tick();
    }
    if !alive(world, id) {
        fail(
            ac,
            "a cart pusher out of the water died while the flood was up",
        );
    }
}

/// AC-1: a cart pusher the flood catches drowns within two game days.
#[test]
fn a_cart_pusher_the_flood_catches_drowns() {
    let mut world = floodplain_world();
    let id = cart_pusher(&mut world, WATER_EDGE);
    wait_until_the_flood_covers_the_cart(&mut world, id, "AC-1");
    drown_within_two_days(&mut world, id, "AC-1");
}

/// AC-1: a cart pusher on dry land lives through the flood.
#[test]
fn a_cart_pusher_on_dry_land_lives() {
    let mut world = floodplain_world();
    let id = cart_pusher(&mut world, DRY_ROAD);
    wait_until_the_flood_is_up(&mut world, "AC-1");
    lives_through_the_flood(&mut world, id, "AC-1");
}

/// AC-1: a cart pusher on a working ferry crossing lives through the flood: the
/// crossing is road over the water, not open flood water, and the flood must not drown
/// a cart that is on it.
#[test]
fn a_cart_pusher_on_a_ferry_crossing_lives() {
    let mut world = floodplain_world();
    let id = cart_pusher(&mut world, FERRY_LANE);
    wait_until_the_flood_is_up(&mut world, "AC-1");
    lives_through_the_flood(&mut world, id, "AC-1");
}
