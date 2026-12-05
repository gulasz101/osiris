//! Plazas and gardens are marks on the ground, as in the original, not buildings:
//!
//! - a plaza goes only on a paved road, as the road's plaza mark (`0x80` in the
//!   bitfields), and a dragged plaza marks and charges only the paved road tiles it
//!   covers;
//! - gardens are ground marks (`terrain::GARDEN`) that draw as one 2x2 or 3x3 garden
//!   when they stand in such a block;
//! - a garden building in an older saved game becomes ground marks on load;
//! - clearing the land removes both marks.
//!
//! The contract these tests pin, for the change `sim-beautification-marks`:
//!
//! - The original's Plaza (building type 38 in `data/buildings.toml`) and Gardens
//!   (`kind::GARDENS`, 39) reached through `Command::Build { kind, x, y, x1, y1 }` are
//!   the mark tools: they walk the whole dragged rectangle (like `kind::VACANT_LOT`
//!   does), not just its far corner. The plaza kind belongs beside the others as
//!   `kind::PLAZA = 38`; it is written out here so the tests compile before it exists.
//! - A plaza tile keeps its `terrain::ROAD` and gets the plaza bit; it never gets
//!   `terrain::BUILDING`, never owns a building id, and no `kind::PLAZA` building is
//!   created. A road is paved as `TileRules::road_image` draws it (desirability above
//!   4, or above 0 within a fountain's range); a dirt road and clear land take no
//!   plaza, and a drag with no paved road tile in it is refused.
//! - A garden tile gets `terrain::GARDEN` and no building.
//! - `World::load` turns a garden building of an older save into ground marks.
//! - `Command::Clear` takes the plaza bit off the road and the garden mark off the
//!   ground.
//!
//! The tests build a synthetic 40x40 world from `Defs::default()`, `Balance::default()`
//! and a blank `Scenario`, with made-up image ids for roads, plazas and gardens, so
//! they need no game data and give the same result on the Mac and in CI. Each failing
//! test prints the line the factory reads, `AC-1: FAIL <why>`, before it panics;
//! `beautification-marks-check.sh` turns that into the acceptance criterion's report.

use osiris_formats::Scenario;
use osiris_formats::chunks::GRID_TILES;
use osiris_sim::buildings::{Building, kind};
use osiris_sim::defs::BuildingDef;
use osiris_sim::map::terrain;
use osiris_sim::tiles::{ContextCounters, TileRules};
use osiris_sim::world::{BuildingStats, TYPE_CLEAR_LAND};
use osiris_sim::{Balance, Command, Defs, Outcome, World, terrain_images};
use std::sync::Arc;

const WIDTH: i32 = 40;
const HEIGHT: i32 = 40;

/// The original's Plaza, building type 38 in `data/buildings.toml` (`kind::PLAZA`);
/// the garden tool is `kind::GARDENS` (39) next to it.
const PLAZA: u16 = 38;
/// What the made-up balance tables charge a tile of each.
const PLAZA_COST: i32 = 12;
const GARDEN_COST: i32 = 8;

/// The made-up image ids, so a test can tell a paved road, a dirt road, a plaza and a
/// garden apart by the image the map holds.
const PAVED_ROAD_IMAGE: u32 = 500;
const DIRT_ROAD_IMAGE: u32 = 100;
const PLAZA_IMAGE: u32 = 900;
const GARDEN_IMAGE: u32 = 700;

/// A centre-of-the-map tile: inside the diamond the terrain passes draw, as every
/// playable tile of a real map is.
const TILE: (i32, i32) = (19, 19);

/// Prints the acceptance criterion's failing line, then fails the test.
fn fail(ac: &str, why: &str) -> ! {
    println!("{ac}: FAIL {why}");
    panic!("{ac}: {why}");
}

/// Prints `AC-1: FAIL` for every problem, in one line, or returns when there are none.
fn report(problems: Vec<String>) {
    if !problems.is_empty() {
        fail("AC-1", &problems.join("; "));
    }
}

/// The mark tools' definitions, made up: one tile each and flagged as beautification,
/// which is all the placement rules need to know about them. The terrain image ids are
/// made up too, and told apart by the road and garden passes.
fn defs() -> Defs {
    let mut defs = Defs::default();
    defs.terrain.road = PAVED_ROAD_IMAGE;
    defs.terrain.dirt_road = DIRT_ROAD_IMAGE;
    defs.terrain.plaza = PLAZA_IMAGE;
    defs.terrain.garden = GARDEN_IMAGE;
    defs.buildings = vec![None; kind::GARDENS as usize + 1];
    defs.buildings[PLAZA as usize] =
        Some(BuildingDef { id: PLAZA, key: "plaza".into(), size: 1, flags: vec!["is_beautification".into()], ..Default::default() });
    defs.buildings[kind::GARDENS as usize] = Some(BuildingDef {
        id: kind::GARDENS,
        key: "gardens".into(),
        size: 1,
        flags: vec!["is_beautification".into(), "no_road_access".into()],
        ..Default::default()
    });
    defs
}

/// The balance tables' cost of each mark tool and of a cleared tile.
fn balance() -> Balance {
    let mut balance = Balance::default();
    balance.stats = vec![BuildingStats::default(); kind::GARDENS as usize + 1];
    balance.stats[PLAZA as usize].cost = PLAZA_COST;
    balance.stats[kind::GARDENS as usize].cost = GARDEN_COST;
    balance.stats[TYPE_CLEAR_LAND].cost = 4;
    balance
}

/// A flat 40x40 map of bare land (terrain 0) that everything may be built on, with
/// every disaster switched off, so the only change in a test is the one the test makes
/// itself.
fn flat_world() -> World {
    let mut scenario = Scenario::default();
    scenario.info.width = WIDTH;
    scenario.info.height = HEIGHT;
    scenario.info.initial_funds = 100_000;
    scenario.images = vec![0; GRID_TILES];
    scenario.edges = vec![0; GRID_TILES];
    scenario.terrain = vec![0; GRID_TILES];
    scenario.bitfields = vec![0; GRID_TILES];
    scenario.random = vec![0; GRID_TILES];
    scenario.elevation = vec![0; GRID_TILES];
    scenario.soil_fertility = vec![0; GRID_TILES];
    scenario.vegetation_growth = vec![0; GRID_TILES];
    scenario.moisture = vec![0; GRID_TILES];

    let mut world = World::new(&scenario, Arc::new(defs()), Arc::new(balance()));
    world.start(&scenario);
    // Everything may be built, as in a sandbox city.
    world.scenario_allowed = None;
    world.treasury = 100_000;
    world.rules.fire = false;
    world.rules.collapse = false;
    world.rules.disasters = false;
    world.rules.floods = false;
    world.rules.disease = false;
    world
}

/// Lays a road tile and draws it as the game draws roads: paved in a desirable place,
/// dirt elsewhere. Both the image and the desirability grid then say whether the road
/// is paved.
fn road(world: &mut World, x: i32, y: i32, desirability: i8) {
    world.map.terrain.update(x, y, |t| t | terrain::ROAD);
    world.desirability.set(x, y, desirability);
    let mut counters = ContextCounters::default();
    let mut rules = TileRules { defs: &world.defs, counters: &mut counters, desirability: &world.desirability };
    rules.road_image(&mut world.map, x, y);
}

/// A paved road, as the game draws one where the desirability is above 4.
fn paved_road(world: &mut World, x: i32, y: i32) {
    road(world, x, y, 20);
}

/// A dirt road, as the game draws one where the desirability is 0.
fn dirt_road(world: &mut World, x: i32, y: i32) {
    road(world, x, y, 0);
}

/// Whether the road tile at `(x, y)` carries the plaza mark.
fn plaza_marked(world: &World, x: i32, y: i32) -> bool {
    world.map.bitfields.at_or(x, y, 0) & 0x80 != 0
}

/// Builds `kind` over the rectangle, one command as the player's drag is.
fn build(world: &mut World, kind: u16, (x, y): (i32, i32), (x1, y1): (i32, i32)) -> Outcome {
    world.apply(&Command::Build { kind, x, y, x1, y1 })
}

/// Redraws the whole terrain so the tests can read the image each tile ends up with.
fn redraw(world: &mut World) {
    terrain_images::rebuild(&mut world.map, &world.defs);
}

/// Every tile of the rectangle from `(x, y)` to `(x1, y1)`, both corners included.
fn rectangle((x, y): (i32, i32), (x1, y1): (i32, i32)) -> Vec<(i32, i32)> {
    (y..=y1).flat_map(|yy| (x..=x1).map(move |xx| (xx, yy))).collect()
}

/// AC-1: a plaza on a paved road is the road's plaza mark and not a building: the
/// road stays a road, no building stands on it, the tile is drawn as a plaza, and the
/// tile is charged for.
#[test]
fn a_plaza_marks_a_paved_road_and_is_not_a_building() {
    let mut world = flat_world();
    let (x, y) = TILE;
    paved_road(&mut world, x, y);
    let before = world.treasury;

    let mut problems = Vec::new();
    match build(&mut world, PLAZA, (x, y), (x, y)) {
        Outcome::Done { items, cost } => {
            if items != 1 {
                problems.push(format!("a plaza on one paved road tile placed {items} tiles, expected 1"));
            }
            if cost != PLAZA_COST {
                problems.push(format!("a plaza on one paved road tile cost {cost}, expected {PLAZA_COST}"));
            }
        }
        other => problems.push(format!("a plaza on a paved road was refused: {other:?}")),
    }
    if !plaza_marked(&world, x, y) {
        problems.push(format!("the paved road tile {x},{y} carries no plaza mark"));
    }
    if !world.map.terrain_is(x, y, terrain::ROAD) {
        problems.push(format!("the plaza tile {x},{y} is no longer a road"));
    }
    if world.map.terrain_is(x, y, terrain::BUILDING) {
        problems.push(format!("the plaza tile {x},{y} is marked as built on"));
    }
    if world.map.building.at_or(x, y, 0) != 0 {
        problems.push(format!("the plaza tile {x},{y} belongs to a building"));
    }
    if world.buildings.count_of(PLAZA) != 0 {
        problems.push(format!("a plaza became {} buildings instead of road marks", world.buildings.count_of(PLAZA)));
    }
    let spent = before - world.treasury;
    if spent != PLAZA_COST {
        problems.push(format!("the plaza cost {spent} deben of the treasury, expected {PLAZA_COST}"));
    }

    redraw(&mut world);
    let image = world.map.images.at_or(x, y, 0);
    if !(PLAZA_IMAGE..PLAZA_IMAGE + 8).contains(&image) {
        problems.push(format!("the plaza tile {x},{y} is drawn with image {image}, not a plaza image ({PLAZA_IMAGE}..{})", PLAZA_IMAGE + 8));
    }
    report(problems);
}

/// AC-1: a plaza goes only on a paved road: a dirt road and clear land take none, and
/// nothing is charged for a refused plaza.
#[test]
fn a_plaza_is_refused_off_a_paved_road() {
    let mut world = flat_world();
    let (x, y) = TILE;
    dirt_road(&mut world, x, y);
    let (cx, cy) = (x + 6, y + 6);
    let before = world.treasury;

    let mut problems = Vec::new();
    match build(&mut world, PLAZA, (x, y), (x, y)) {
        Outcome::Done { items, cost } => problems.push(format!("a plaza on a dirt road was accepted: {items} tiles for {cost} deben")),
        Outcome::Invalid(_) => {}
        other => problems.push(format!("a plaza on a dirt road failed oddly: {other:?}")),
    }
    if plaza_marked(&world, x, y) {
        problems.push(format!("a plaza marked the dirt road tile {x},{y}"));
    }
    match build(&mut world, PLAZA, (cx, cy), (cx, cy)) {
        Outcome::Done { items, cost } => problems.push(format!("a plaza on clear land was accepted: {items} tiles for {cost} deben")),
        Outcome::Invalid(_) => {}
        other => problems.push(format!("a plaza on clear land failed oddly: {other:?}")),
    }
    if plaza_marked(&world, cx, cy) {
        problems.push(format!("a plaza marked the clear land tile {cx},{cy}"));
    }
    if world.treasury != before {
        problems.push(format!("a refused plaza charged {} deben", before - world.treasury));
    }
    report(problems);
}

/// AC-1: a dragged plaza marks and charges only the paved road tiles it covers, and a
/// drag with no paved road tile anywhere in it is refused.
#[test]
fn a_dragged_plaza_marks_and_charges_only_paved_roads() {
    let mut world = flat_world();
    let y = TILE.1;
    let (paved_a, dirt, land, paved_b) = ((19, y), (20, y), (21, y), (22, y));
    paved_road(&mut world, paved_a.0, paved_a.1);
    dirt_road(&mut world, dirt.0, dirt.1);
    paved_road(&mut world, paved_b.0, paved_b.1);
    let before = world.treasury;

    let mut problems = Vec::new();
    match build(&mut world, PLAZA, paved_a, paved_b) {
        Outcome::Done { items, cost } => {
            if items != 2 {
                problems.push(format!("a plaza dragged over 4 tiles, 2 of them paved roads, marked {items} tiles, expected 2"));
            }
            let expected = 2 * PLAZA_COST;
            if cost != expected {
                problems.push(format!("the dragged plaza cost {cost} deben, expected {expected}"));
            }
        }
        other => problems.push(format!("a plaza dragged over its paved road tiles was refused: {other:?}")),
    }
    for (x, py) in [paved_a, paved_b] {
        if !plaza_marked(&world, x, py) {
            problems.push(format!("the paved road tile {x},{py} was left unmarked"));
        }
    }
    for (x, py) in [dirt, land] {
        if plaza_marked(&world, x, py) {
            problems.push(format!("the plaza marked tile {x},{py}, which is not a paved road"));
        }
    }
    let spent = before - world.treasury;
    if spent != 2 * PLAZA_COST {
        problems.push(format!("the dragged plaza charged {spent} deben, expected {}", 2 * PLAZA_COST));
    }

    // A drag with no paved road tile under it is refused, and charges nothing.
    let (dx, dy) = (dirt.0, dirt.1 + 1);
    dirt_road(&mut world, dx, dy);
    let before = world.treasury;
    match build(&mut world, PLAZA, (dx, dy), (dx + 1, dy + 1)) {
        Outcome::Done { items, cost } => problems.push(format!("a plaza dragged over a dirt road and clear land was accepted: {items} tiles for {cost} deben")),
        Outcome::Invalid(_) => {}
        other => problems.push(format!("a plaza dragged over a dirt road and clear land failed oddly: {other:?}")),
    }
    if world.treasury != before {
        problems.push(format!("the refused drag charged {} deben", before - world.treasury));
    }
    report(problems);
}

/// AC-1: gardens are ground marks, not buildings: a dragged 2x2 garden marks all four
/// tiles as garden ground and charges for all four, and leaves no building behind.
#[test]
fn gardens_are_ground_marks_not_buildings() {
    let mut world = flat_world();
    let corner = TILE;
    let far = (corner.0 + 1, corner.1 + 1);
    let before = world.treasury;

    let mut problems = Vec::new();
    match build(&mut world, kind::GARDENS, corner, far) {
        Outcome::Done { items, cost } => {
            if items != 4 {
                problems.push(format!("a dragged 2x2 garden marked {items} tiles, expected 4"));
            }
            let expected = 4 * GARDEN_COST;
            if cost != expected {
                problems.push(format!("the 2x2 garden cost {cost} deben, expected {expected}"));
            }
        }
        other => problems.push(format!("a dragged 2x2 garden was refused: {other:?}")),
    }
    for (x, y) in rectangle(corner, far) {
        if !world.map.terrain_is(x, y, terrain::GARDEN) {
            problems.push(format!("the garden tile {x},{y} is not marked as garden ground"));
        }
        if world.map.terrain_is(x, y, terrain::BUILDING) {
            problems.push(format!("the garden tile {x},{y} is marked as built on"));
        }
        if world.map.building.at_or(x, y, 0) != 0 {
            problems.push(format!("the garden tile {x},{y} belongs to a building"));
        }
    }
    if world.buildings.count_of(kind::GARDENS) != 0 {
        problems.push(format!("a garden became {} buildings instead of ground marks", world.buildings.count_of(kind::GARDENS)));
    }
    let spent = before - world.treasury;
    if spent != 4 * GARDEN_COST {
        problems.push(format!("the 2x2 garden charged {spent} deben, expected {}", 4 * GARDEN_COST));
    }
    report(problems);
}

/// AC-1: gardens draw as one 2x2 or one 3x3 garden, as in the original, not as single
/// tiles side by side.
#[test]
fn gardens_join_into_one_2x2_or_3x3_garden() {
    let mut problems = Vec::new();

    // A 2x2 garden: one image over all four tiles, a 2x2 garden image.
    let mut world = flat_world();
    let corner = TILE;
    let far = (corner.0 + 1, corner.1 + 1);
    match build(&mut world, kind::GARDENS, corner, far) {
        Outcome::Done { .. } => {}
        other => problems.push(format!("the 2x2 garden was refused: {other:?}")),
    }
    redraw(&mut world);
    let image = world.map.images.at_or(corner.0, corner.1, 0);
    for (x, y) in rectangle(corner, far) {
        let tile = world.map.images.at_or(x, y, 0);
        if tile != image {
            problems.push(format!("the 2x2 garden tile {x},{y} is drawn with image {tile}, its corner with {image}"));
        }
    }
    if !(GARDEN_IMAGE + 4..=GARDEN_IMAGE + 6).contains(&image) {
        problems.push(format!("the 2x2 garden is drawn with image {image}, not a 2x2 garden image ({GARDEN_IMAGE}+4..{GARDEN_IMAGE}+6)"));
    }

    // A 3x3 garden: one image over all nine tiles, the 3x3 garden image.
    let mut world = flat_world();
    let corner = TILE;
    let far = (corner.0 + 2, corner.1 + 2);
    match build(&mut world, kind::GARDENS, corner, far) {
        Outcome::Done { .. } => {}
        other => problems.push(format!("the 3x3 garden was refused: {other:?}")),
    }
    redraw(&mut world);
    let image = world.map.images.at_or(corner.0, corner.1, 0);
    for (x, y) in rectangle(corner, far) {
        let tile = world.map.images.at_or(x, y, 0);
        if tile != image {
            problems.push(format!("the 3x3 garden tile {x},{y} is drawn with image {tile}, its corner with {image}"));
        }
    }
    if image != GARDEN_IMAGE + 7 {
        problems.push(format!("the 3x3 garden is drawn with image {image}, not the 3x3 garden image {}", GARDEN_IMAGE + 7));
    }
    report(problems);
}

/// AC-1: a garden building of an older saved game becomes ground marks on load, and
/// the buildings that are not gardens stay.
#[test]
fn old_garden_buildings_become_marks_on_load() {
    let mut world = flat_world();
    let (x, y) = TILE;
    let well = world.create_building(kind::WELL, x + 10, y + 10);
    let mut gardens = Vec::new();
    for gx in x..x + 2 {
        let id = world.buildings.insert(Building { kind: kind::GARDENS, x: gx, y, size: 1, ..Default::default() });
        world.map.terrain.update(gx, y, |t| t | terrain::BUILDING);
        world.map.building.set(gx, y, id);
        gardens.push((gx, y));
    }

    // An older saved game: the oldest version the game still reads, so the load has
    // the garden buildings to turn into marks. The body is this build's own save.
    let mut saved = world.save().expect("save the city before the load");
    saved[8..12].copy_from_slice(&1u32.to_le_bytes());
    let loaded = World::load(&saved, world.defs.clone(), world.balance.clone()).expect("load the older saved game");

    let mut problems = Vec::new();
    let left = loaded.buildings.count_of(kind::GARDENS);
    if left != 0 {
        problems.push(format!("{left} garden buildings are still buildings after the load"));
    }
    for &(gx, gy) in &gardens {
        if !loaded.map.terrain_is(gx, gy, terrain::GARDEN) {
            problems.push(format!("the old garden building's tile {gx},{gy} is not garden ground after the load"));
        }
        if loaded.map.terrain_is(gx, gy, terrain::BUILDING) {
            problems.push(format!("the old garden building's tile {gx},{gy} is still marked as built on after the load"));
        }
        if loaded.map.building.at_or(gx, gy, 0) != 0 {
            problems.push(format!("the old garden building's tile {gx},{gy} still belongs to a building after the load"));
        }
    }
    if loaded.buildings.get(well).is_none() {
        problems.push("the load took a building that is not a garden".to_owned());
    }
    report(problems);
}

/// AC-1: clearing the land removes the plaza mark from the road and the garden mark
/// from the ground.
#[test]
fn clearing_removes_the_plaza_and_garden_marks() {
    let mut world = flat_world();
    let (px, py) = TILE;
    let garden = (px + 2, py + 2);
    let far = (px + 3, py + 3);
    paved_road(&mut world, px, py);

    let mut problems = Vec::new();
    if !matches!(build(&mut world, PLAZA, (px, py), (px, py)), Outcome::Done { .. }) {
        problems.push(format!("the fixture plaza on {px},{py} was refused before clearing"));
    }
    if !matches!(build(&mut world, kind::GARDENS, garden, far), Outcome::Done { .. }) {
        problems.push(format!("the fixture garden at {garden:?} was refused before clearing"));
    }

    // Clear the rectangle over both marks, as the player's Clear Land tool does.
    world.apply(&Command::Clear { x0: px, y0: py, x1: far.0, y1: far.1 });

    if plaza_marked(&world, px, py) {
        problems.push(format!("clearing left the plaza mark on {px},{py}"));
    }
    for (x, y) in rectangle(garden, far) {
        if world.map.terrain_is(x, y, terrain::GARDEN) {
            problems.push(format!("clearing left the garden mark on {x},{y}"));
        }
    }
    report(problems);
}
