//! Fire bug C: a fireman who reaches a burning ruin stands at it, faces it and sprays
//! water for a while before the ruin goes out, the splash plays when he starts rather
//! than as rubble appears, and the app draws his `fight_fire` animation.
//!
//! The source of truth is the original (Akhenaten, `figure_fireman.cpp`): on arrival he
//! goes `ACTION_5_FIREMAN_AT_FIRE` with `wait_ticks = 50`, and stays until that reaches
//! zero and he has shown one full `fight_fire` animation (36 frames); the splash
//! (`Wavs/fire.wav`, osiris's `effects::FIRE`) plays when he starts spraying, and the
//! ruin turns to rubble later and silently.
//!
//! The city is laid out here rather than read from the game: a flat 80x80 grid of road
//! with a firehouse at (40, 10), as in `fire_fighting.rs`, the fireman at (6, 10) and
//! the ruin at (15, 11), exactly the house's 25-tile reach away. Running needs no game
//! data at all, so the tests report the same thing on any machine.
//!
//! Each failing check prints the line the factory reads, `AC-1: FAIL <why>`, before it
//! panics; `fireman-at-fire-check.sh` turns that into the acceptance criterion's report.

use osiris_formats::Scenario;
use osiris_formats::chunks::GRID_TILES;
use osiris_sim::buildings::{BuildingId, kind};
use osiris_sim::effects::{self, Fx};
use osiris_sim::figures::{self, Travel};
use osiris_sim::map::terrain;
use osiris_sim::services::action::{self, AT_FIRE};
use osiris_sim::services::{figure_kind::FIREMAN, fireman_anim};
use osiris_sim::time::TICKS_PER_DAY;
use osiris_sim::{Balance, Defs, World};
use std::sync::Arc;

const WIDTH: i32 = 80;
const HEIGHT: i32 = 80;
/// The firehouse, on the road row.
const HOME: (i32, i32) = (40, 10);
/// The burning ruin: 25 tiles from the firehouse, the edge of its reach, and 9 tiles
/// from the fireman, so he has to walk to it but can.
const RUIN: (i32, i32) = (15, 11);
/// Where the fireman starts, on the road west of the ruin.
const FIREMAN_START: (i32, i32) = (6, 10);
/// Days he has to reach the fire and put it out.
const DAYS: usize = 8;
/// The original waits this many ticks at the fire (`wait_ticks = 50`).
const AT_FIRE_TICKS: u64 = 50;
/// One full `fight_fire` animation is this many frames, shown a frame a tick.
const SPRAY_FRAMES: u64 = 36;

/// Prints the acceptance criterion's failing line, then fails the test.
fn fail(ac: &str, why: &str) -> ! {
    println!("{ac}: FAIL {why}");
    panic!("{ac}: {why}");
}

/// A flat city of open road, with a firehouse at (40, 10). The tests add the ruin and
/// the fireman they need.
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
    let firehouse = world.create_building(kind::FIREHOUSE, HOME.0, HOME.1);
    if let Some(b) = world.buildings.get_mut(firehouse) {
        b.workers = 3;
    }
    world
}

fn firehouse(world: &World) -> BuildingId {
    world.map.building.at_or(HOME.0, HOME.1, 0)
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
        f.action = action::ROAMING;
        f.roam_left = 100_000;
    }
    id
}

/// The city for one of the tests: firehouse, one fireman on the road, one burning ruin.
fn city_with_a_fire() -> (World, u32) {
    let mut world = city();
    let id = fireman(&mut world, FIREMAN_START.0, FIREMAN_START.1);
    burning_ruin(&mut world, RUIN.0, RUIN.1);
    (world, id)
}

/// AC-1: the fireman reaches the fire, stays at least 50 ticks (one 36-frame spray) in
/// `AT_FIRE` without moving, the ruin keeps burning the whole time he sprays, and it is
/// gone within a day of his leaving.
#[test]
fn fireman_stays_at_the_fire() {
    let (mut world, id) = city_with_a_fire();
    let mut at_fire_ticks: u64 = 0;
    let mut stand: Option<(i32, i32)> = None;
    let mut left = false;
    for _ in 0..DAYS * TICKS_PER_DAY as usize {
        world.tick();
        let Some(f) = world.figures.get(id).filter(|f| !f.dead) else {
            fail("AC-1", "the fireman vanished before he reached the fire");
        };
        if f.action == action::AT_FIRE {
            if stand.is_none() {
                stand = Some((f.x, f.y));
                if !still_burning(&world, RUIN.0, RUIN.1) {
                    fail("AC-1", &format!("the ruin at {},{} was already out when he reached it", RUIN.0, RUIN.1));
                }
            }
            at_fire_ticks += 1;
            if Some((f.x, f.y)) != stand {
                fail("AC-1", &format!("the fireman moved to {},{} while standing at the fire on {},{}", f.x, f.y, stand.unwrap().0, stand.unwrap().1));
            }
            if !still_burning(&world, RUIN.0, RUIN.1) {
                fail("AC-1", "the ruin went out while the fireman was still standing at it, not when he left");
            }
        } else if stand.is_some() {
            if f.action != action::ROAMING && f.action != action::RETURNING {
                fail("AC-1", &format!("after the fire the fireman's action is {}, neither roaming nor returning", f.action));
            }
            left = true;
            break;
        }
    }
    if stand.is_none() {
        fail("AC-1", &format!("the fireman never reached {AT_FIRE} in {DAYS} days"));
    }
    if !left {
        fail("AC-1", &format!("the fireman was still standing at the fire after {DAYS} days"));
    }
    if at_fire_ticks < AT_FIRE_TICKS {
        fail("AC-1", &format!("the fireman stood at the fire {at_fire_ticks} ticks, fewer than the original's {AT_FIRE_TICKS}"));
    }
    if at_fire_ticks < SPRAY_FRAMES {
        fail("AC-1", &format!("the fireman stood at the fire {at_fire_ticks} ticks, not even one {SPRAY_FRAMES}-frame spray"));
    }
    for _ in 0..TICKS_PER_DAY as usize {
        if !still_burning(&world, RUIN.0, RUIN.1) {
            return;
        }
        world.tick();
    }
    fail("AC-1", &format!("the ruin at {},{} was still burning a day after he left the fire", RUIN.0, RUIN.1));
}

/// AC-1: while he sprays, the fireman faces the ruin, the way the walker code turns a
/// figure toward its target (`figures::direction_to`).
#[test]
fn fireman_faces_the_fire() {
    let (mut world, id) = city_with_a_fire();
    let mut seen = false;
    for _ in 0..DAYS * TICKS_PER_DAY as usize {
        world.tick();
        let Some(f) = world.figures.get(id).filter(|f| !f.dead) else {
            fail("AC-1", "the fireman vanished before he reached the fire");
        };
        if f.action != action::AT_FIRE {
            if seen {
                return;
            }
            continue;
        }
        seen = true;
        let Some(want) = figures::direction_to((f.x, f.y), RUIN) else {
            fail("AC-1", &format!("the fireman stands on the ruin's own tile {},{} while at the fire", RUIN.0, RUIN.1));
        };
        if f.direction != want {
            fail("AC-1", &format!("at the fire on {},{} he faces direction {}, not {want} toward the ruin at {},{}", f.x, f.y, f.direction, RUIN.0, RUIN.1));
        }
    }
    if !seen {
        fail("AC-1", &format!("the fireman never reached {AT_FIRE} in {DAYS} days, so his facing was never seen"));
    }
}

/// AC-1: the splash (`effects::FIRE`) plays when he starts spraying, not before, and
/// nothing plays when the ruin turns to rubble.
#[test]
fn splash_when_spraying_not_when_rubble() {
    let (mut world, id) = city_with_a_fire();
    // Only the effects of this run are looked at.
    world.fx.clear();

    let mut entered: Option<u64> = None;
    let mut last_at_fire: u64 = 0;
    let mut left = false;
    for _ in 0..DAYS * TICKS_PER_DAY as usize {
        world.tick();
        let tick = world.time.total_ticks;
        let Some(f) = world.figures.get(id).filter(|f| !f.dead) else {
            fail("AC-1", "the fireman vanished before the splash was seen");
        };
        if f.action == action::AT_FIRE {
            entered.get_or_insert(tick);
            last_at_fire = tick;
        } else if entered.is_some() {
            left = true;
            break;
        }
    }
    let Some(entered) = entered else {
        fail("AC-1", &format!("the fireman never reached {AT_FIRE} in {DAYS} days, so the splash was never seen"));
    };
    if !left {
        fail("AC-1", &format!("the fireman was still at the fire after {DAYS} days, so the splash's end was never seen"));
    }

    if world.fx.iter().any(|(t, fx)| *t < entered && matches!(fx, Fx::Sound(effects::FIRE))) {
        fail("AC-1", "the splash played before the fireman reached the fire");
    }
    if !world.fx.iter().any(|(t, fx)| (entered..=last_at_fire).contains(t) && matches!(fx, Fx::Sound(effects::FIRE))) {
        fail("AC-1", &format!("no splash on ticks {entered}..={last_at_fire} while the fireman stood at the fire"));
    }

    // The ruin goes out when he leaves; wait for the rubble.
    let mut rubble_tick = None;
    for _ in 0..TICKS_PER_DAY as usize {
        if !still_burning(&world, RUIN.0, RUIN.1) {
            rubble_tick = Some(world.time.total_ticks);
            break;
        }
        world.tick();
    }
    let Some(rubble_tick) = rubble_tick else {
        fail("AC-1", &format!("the ruin at {},{} was still burning a day after he left the fire", RUIN.0, RUIN.1));
    };
    // The splash is the sound of spraying, not of demolition: nothing noisy at the
    // rubble, from the tick it appears.
    let loud = |fx: &Fx| matches!(fx, Fx::Sound(s) if *s == effects::FIRE || *s == effects::CRASH || *s == effects::DIG);
    if let Some((t, _)) = world.fx.iter().find(|(t, fx)| *t > last_at_fire && loud(fx)) {
        fail("AC-1", &format!("a sound was queued on tick {t} at the rubble (gone on tick {rubble_tick}), after his last spray on tick {last_at_fire}"));
    }
}

/// AC-1: at the fire the screen draws the `fight_fire` animation; walking to it and
/// roaming use the ordinary `walk`.
#[test]
fn fight_fire_animation() {
    if fireman_anim(action::AT_FIRE) != "fight_fire" {
        fail("AC-1", &format!("{AT_FIRE} draws '{}', not 'fight_fire'", fireman_anim(action::AT_FIRE)));
    }
    if fireman_anim(action::FIRE_FIGHTING) != "walk" {
        fail("AC-1", &format!("walking to the fire draws '{}', not 'walk'", fireman_anim(action::FIRE_FIGHTING)));
    }
    if fireman_anim(action::ROAMING) != "walk" {
        fail("AC-1", &format!("roaming draws '{}', not 'walk'", fireman_anim(action::ROAMING)));
    }
}
