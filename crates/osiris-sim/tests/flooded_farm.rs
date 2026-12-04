//! A flooded floodplain farm must draw no crops and no farmer (flood bug B, GUL-2715).
//!
//! The original leaves the farm's ornaments off while the flood is on its ground
//! (Akhenaten, `building_farm::draw_ornaments_and_animations_height`: a flooded farm
//! returns before it draws the crops and the workers). Osiris draws nine "stick" crop
//! overlays over the water instead. These tests drive a real flood over a farm built on
//! a made-up map, so they need no game data and give the same answer on the Mac and in
//! CI.
//!
//! Each failing check prints the line the factory reads, `AC-1: FAIL <why>`, before it
//! panics; `flooded-farm-check.sh` turns that into the acceptance criterion's report.

use osiris_formats::Scenario;
use osiris_formats::chunks::{GRID_SIZE, GRID_TILES};
use osiris_sim::buildings::{BuildingId, kind};
use osiris_sim::defs::{Anim, BuildingDef};
use osiris_sim::farms::PROGRESS_MAX;
use osiris_sim::map::terrain;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

const WIDTH: i32 = 40;
const HEIGHT: i32 = 40;
/// The river runs down these two columns; the floodplain lies east of it.
const RIVER_COLUMNS: (i32, i32) = (10, 11);
/// The floodplain patch: floodplain row 0 is the column next to the river.
const FLOODPLAIN_X: (i32, i32) = (12, 20);
const FLOODPLAIN_Y: (i32, i32) = (5, 25);
/// The farm's type: a floodplain farm. Its definition is made up in `defs`.
const FARM: u16 = kind::FARM_FIRST;
const FARM_X: i32 = 12;
const FARM_Y: i32 = 14;
const FARM_SIZE: i32 = 3;
/// Ticks to wait for the water to reach the farm, and then to leave it again. The flood
/// rises from cycle 14 of a 392-cycle pseudo-year, and crosses the nine-tile floodplain
/// in nine cycles, so this is generous on both sides.
const WAIT_FOR_FLOOD: usize = 2_000;
const WAIT_FOR_DRY: usize = 20_000;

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

/// The farm's definition, made up: 3x3, flagged as a farm, with the crop and farmland
/// animations the drawing reads. A floodplain farm draws nine crop tiles.
fn defs() -> Defs {
    let mut defs = Defs::default();
    defs.buildings = vec![None; FARM as usize + 1];
    defs.buildings[FARM as usize] = Some(BuildingDef {
        id: FARM,
        key: "farm".into(),
        size: FARM_SIZE,
        flags: vec!["is_farm".into()],
        anims: [
            ("crops".to_string(), Anim { image: 500, ..Default::default() }),
            ("farmland".to_string(), Anim { image: 400, ..Default::default() }),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    });
    defs
}

/// The `floodplain_settings` chunk the flood reads: season 0 (the flood rises from cycle
/// 14), a duration of 40 cycles, and a full quality so the water does reach the farm.
fn flood_settings() -> Vec<u8> {
    let mut bytes = vec![0u8; 36];
    bytes[0] = 0; // season_initial
    bytes[4..8].copy_from_slice(&40i32.to_le_bytes()); // duration_initial
    bytes[8] = 100; // quality_initial
    bytes[20] = 100; // quality_current
    bytes[32] = 100; // quality_last
    bytes
}

/// A river down two columns, one floodplain patch, and one floodplain farm in the
/// flood's first row, with its crop half grown. Disasters are off so the flood is the
/// only thing that can change the farm.
fn flooded_farm_world() -> (World, BuildingId) {
    let mut scenario = Scenario::default();
    scenario.info.width = WIDTH;
    scenario.info.height = HEIGHT;
    scenario.info.start_year = -3000;
    scenario.info.initial_funds = 10_000;
    scenario.terrain = vec![0; GRID_TILES];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * GRID_SIZE as i32 + x) as usize;
            scenario.terrain[i] = if x >= RIVER_COLUMNS.0 && x <= RIVER_COLUMNS.1 {
                terrain::WATER
            } else if x >= FLOODPLAIN_X.0 && x <= FLOODPLAIN_X.1 && y >= FLOODPLAIN_Y.0 && y <= FLOODPLAIN_Y.1 {
                terrain::FLOODPLAIN
            } else {
                0 // plain land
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

    let mut world = World::new(&scenario, Arc::new(defs()), Arc::new(Balance::default()));
    world.start(&scenario);
    world.rules.fire = false;
    world.rules.collapse = false;
    world.rules.disasters = false;
    world.rules.disease = false;
    world.rules.floods = true;

    let farm = world.create_building(FARM, FARM_X, FARM_Y);
    if let Some(b) = world.buildings.get_mut(farm) {
        b.progress = PROGRESS_MAX / 2;
    }
    (world, farm)
}

/// Every tile of the farm's footprint.
fn farm_tiles() -> impl Iterator<Item = (i32, i32)> {
    (FARM_Y..FARM_Y + FARM_SIZE).flat_map(|y| (FARM_X..FARM_X + FARM_SIZE).map(move |x| (x, y)))
}

/// The farm's footprint tiles the flood is over now.
fn flooded_tiles(world: &World) -> Vec<(i32, i32)> {
    farm_tiles().filter(|&(x, y)| world.is_flooded(x, y)).collect()
}

/// Ticks until the flood is over at least one tile of the farm, or fails the AC.
fn wait_until_flooded(world: &mut World) -> Vec<(i32, i32)> {
    for _ in 0..WAIT_FOR_FLOOD {
        let flooded = flooded_tiles(world);
        if !flooded.is_empty() {
            return flooded;
        }
        world.tick();
    }
    fail("AC-1", &format!("the flood never reached the farm at {FARM_X},{FARM_Y} within {WAIT_FOR_FLOOD} ticks"));
}

/// AC-1: a floodplain farm shows crop overlays before the flood.
#[test]
fn crops_show_before_the_flood() {
    let (world, farm) = flooded_farm_world();
    let overlays = world.crop_overlays(farm);
    if overlays.is_empty() {
        fail("AC-1", &format!("the floodplain farm at {FARM_X},{FARM_Y} shows no crop overlays before the flood"));
    }
}

/// AC-1: while any tile of the farm is flooded it shows no crop overlays and no farmer.
#[test]
fn flooded_farm_shows_no_crops_and_no_farmer() {
    let (mut world, farm) = flooded_farm_world();
    let flooded = wait_until_flooded(&mut world);
    let where_ = flooded.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(" ");

    let mut problems = Vec::new();
    let overlays = world.crop_overlays(farm);
    if !overlays.is_empty() {
        problems.push(format!("the flooded farm still draws {} crop overlay(s)", overlays.len()));
    }
    if world.farm_worker(farm).is_some() {
        problems.push("the flooded farm still shows a farmer".to_string());
    }
    report("AC-1", problems.into_iter().map(|p| format!("{p} while the water is at {where_}")).collect());
}

/// AC-1: once the water has gone the farm shows its crops again.
#[test]
fn crops_come_back_after_the_flood() {
    let (mut world, farm) = flooded_farm_world();
    wait_until_flooded(&mut world);

    let mut dried = false;
    for _ in 0..WAIT_FOR_DRY {
        world.tick();
        if flooded_tiles(&world).is_empty() {
            dried = true;
            break;
        }
    }
    if !dried {
        fail("AC-1", &format!("the flood never left the farm at {FARM_X},{FARM_Y} within {WAIT_FOR_DRY} ticks of reaching it"));
    }
    if world.buildings.get(farm).is_none() {
        fail("AC-1", &format!("the farm at {FARM_X},{FARM_Y} is gone after the water went"));
    }
    if let Some(b) = world.buildings.get_mut(farm) {
        b.progress = PROGRESS_MAX / 2;
    }
    if world.crop_overlays(farm).is_empty() {
        fail("AC-1", &format!("the farm at {FARM_X},{FARM_Y} shows no crop overlays after the water went"));
    }
}
