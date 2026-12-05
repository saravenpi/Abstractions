//! Voxel tunnels in single player: a shaft and a tunnel under a roof carved beside the robot, a dig
//! through the pick at the floor of the shaft, and the seam with the height field from 5 m. Shots
//! `v01` to `v04`, with `PROBE dig` lines that count the regions, their ops and the brick entities.

use abstractions::craft::arms::form_of;
use abstractions::craft::build::Figure;
use abstractions::craft::matter::Mineral;
use abstractions::craft::pack::mode::{DigMode, Digging};
use abstractions::craft::pack::{Foraged, HarvestTarget};
use abstractions::craft::{Held, Hold};
use abstractions::world::Chunks;
use abstractions::world::digs::Digs;
use abstractions::world::vox::{Dug, Op, Vox, locate};

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "dig";

/// Where the stage digs, fixed on its first frame.
#[derive(Resource, Clone, Copy)]
struct Pit {
    /// The top of the shaft, on the ground.
    shaft: DVec3,
    /// The mouth of the tunnel, on the ground.
    mouth: DVec3,
    /// A direction along the ground, from the robot to the shaft.
    side: DVec3,
    /// A direction along the ground at right angles to it, the way the tunnel runs.
    ahead: DVec3,
}

/// Returns where the stage digs around the robot's feet.
fn site(world: &mut World) -> Pit {
    let anchor = *world.resource::<Anchor>();
    let me = world
        .query_filtered::<&Transform, With<Player>>()
        .iter(world)
        .next()
        .map_or(Vec3::ZERO, |t| t.translation);
    let feet = ground(world, anchor.to_frame(me), 0.0);
    let up = feet.normalize();
    let side = up.cross(DVec3::Y).normalize_or(DVec3::X);
    let ahead = up.cross(side);
    Pit {
        shaft: feet + side * 90.0,
        mouth: feet + side * 90.0 + ahead * 12.0,
        side,
        ahead,
    }
}

/// Carves a sphere of `radius` metres around planet position `at` into the regions, as a pick in single
/// player does. Returns false when the regions refused it, near a cube face edge.
fn carve(world: &mut World, at: DVec3, radius: f32) -> bool {
    let planet = world.resource::<Planet>();
    let (globe, body) = (planet.globe.clone(), planet.body);
    let digs = world.resource::<Digs>().clone();
    let (key, local) = locate(at, (globe.leaf_level(), globe.radius()));
    let op = Op::Sphere {
        centre_q4: (local * 4.0).round().as_ivec3().to_array(),
        r_q4: (radius * 8.0).round() as u16,
    };
    let mut vox = world.resource_mut::<Vox>();
    vox.carve(&globe, (body, key), op, &digs).is_some()
}

/// Carves a shaft 6 m deep, and a ramp from the mouth down to a tunnel 2.5 m under the ground running
/// 8 m ahead, its roof left standing.
fn dig_all(world: &mut World, pit: Pit) -> bool {
    let mut fine = true;
    for k in 0..9 {
        let deep = 0.5 + f64::from(k) * 0.7;
        fine &= carve(world, ground(world, pit.shaft, -deep), 1.0);
    }
    for k in 0..10 {
        let deep = 0.3 + f64::from(k) * 0.4;
        let at = ground(world, pit.shaft - pit.ahead * 10.0, -deep);
        fine &= carve(world, at, 0.6);
    }
    for k in 0..16 {
        let along = f64::from(k) * 0.75;
        let deep = (along * 0.6).min(2.5);
        let at = ground(world, pit.mouth + pit.ahead * along, -deep);
        fine &= carve(world, at, 1.2);
    }
    fine
}

/// Logs the regions of the streamed planet, their ops and the brick entities drawn, as `what`.
fn count(world: &mut World, what: &str) {
    let body = world.resource::<Planet>().body;
    let vox = world.resource::<Vox>();
    let regions = vox.regions(body).count();
    let ops: usize = vox.regions(body).map(|(_, region)| region.ops.len()).sum();
    let level = world.resource::<Planet>().globe.leaf_level();
    let chunks = world.resource::<Chunks>();
    let loaded = vox
        .regions(body)
        .filter(|(key, _)| chunks.leaf(key.id(level)).is_some())
        .count();
    let keys: Vec<_> = vox.regions(body).map(|(key, _)| key.id(level)).collect();
    let mut near: Vec<_> = chunks.leaves_loaded().collect();
    near.sort_by_key(|id| {
        (
            id.x.abs_diff(keys[0].x) + id.y.abs_diff(keys[0].y),
            id.level,
        )
    });
    near.truncate(4);
    say(STAGE, &format!("regions {keys:?} loaded near {near:?}"));
    let census = world.resource::<abstractions::world::vox::Lit>().census();
    say(
        STAGE,
        &format!("{what}: {loaded} leaves loaded, lit {census:?}"),
    );
    let mut big = std::collections::BTreeMap::new();
    let mut meshes = world.query::<(
        &bevy::camera::primitives::Aabb,
        &ViewVisibility,
        Has<bevy::light::NotShadowCaster>,
        Has<bevy::camera::visibility::VisibilityRange>,
        Has<Dug>,
    )>();
    for (aabb, seen, dark, ranged, dug) in meshes.iter(world) {
        let half = aabb.half_extents.x.max(aabb.half_extents.z);
        if half > 7.0 || dug {
            let width = (half * 2.0).round() as i32;
            *big.entry((width, seen.get(), !dark, ranged, dug))
                .or_insert(0) += 1;
        }
    }
    say(
        STAGE,
        &format!("{what}: meshes (width, seen, casts, ranged, dug) -> count {big:?}"),
    );
    let bricks = world.query_filtered::<(), With<Dug>>().iter(world).count();
    say(
        STAGE,
        &format!("{what}: {regions} regions, {ops} ops, {bricks} brick entities"),
    );
}

/// The pick at the floor of the shaft: the robot stands at its rim, a dig lands at the floor, and the
/// ops are counted before and after, which must grow.
fn pick_floor(world: &mut World, Pit { shaft, side, .. }: Pit, held: u32) {
    if held == 1 {
        stand(
            world,
            ground(world, shaft + side * 1.6, 0.0),
            ground(world, shaft, -5.0),
            -1.2,
        );
        count(world, "v03 before the pick");
    }
    if held == 120 {
        let anchor = *world.resource::<Anchor>();
        let at = anchor.to_render(ground(world, shaft + side * 3.0, -0.3));
        world.write_message(Foraged {
            target: HarvestTarget::Ground,
            at,
        });
    }
    if held == 400 {
        count(world, "v03 after the pick");
        shot(world, "v03-pick-shaft-floor");
    }
}

/// Returns a hand holding a flint pickaxe.
pub fn pickaxe() -> Held {
    let form = form_of(Figure::Pickaxe).expect("a catalogue tool");
    let build = form.build(Mineral::Flint).expect("the tool builds");
    Held(Some(Hold {
        id: 1,
        intent: form.intent,
        build,
    }))
}

/// Digs in `mode` with a pickaxe beside the pit and saves a shot: a room of three by three blocks, two
/// deep, or a pad levelled half a metre under the ground by a first blow that locks the height and six
/// more along a line.
fn shaped(
    world: &mut World,
    Pit {
        shaft, side, ahead, ..
    }: Pit,
    held: u32,
    mode: DigMode,
) {
    let block = mode == DigMode::Block;
    let site = shaft - ahead * 20.0 + side * if block { 0.0 } else { 9.0 };
    world.resource_mut::<Held>().set_if_neq(pickaxe());
    if held == 1 {
        *world.resource_mut::<Digging>() = Digging { mode, ..default() };
        stand(
            world,
            ground(world, site + ahead * 5.0, 0.0),
            ground(world, site, -1.0),
            -0.6,
        );
    }
    let blow = held.checked_sub(60).filter(|h| h % 10 == 0).map(|h| h / 10);
    let at = match (block, blow) {
        (true, Some(k)) if k < 18 => {
            let (row, col, deep) = (f64::from(k % 3), f64::from(k / 3 % 3), f64::from(k / 9));
            let over = site + side * (row - 1.0) + ahead * (col - 1.0);
            Some(ground(world, over, -0.3 - deep))
        }
        (false, Some(k)) if k < 7 => {
            let over = site + side * (f64::from(k.max(1)) - 1.0) * 1.5;
            Some(ground(world, over, -0.5))
        }
        _ => None,
    };
    if let Some(at) = at {
        let anchor = *world.resource::<Anchor>();
        world.write_message(Foraged {
            target: HarvestTarget::Ground,
            at: anchor.to_render(at),
        });
    }
    if held == 400 {
        let name = if block {
            "v06-block-room"
        } else {
            "v07-level-pad"
        };
        count(world, name);
        shot(world, name);
    }
}

/// Stands the robot at `feet` looking at `at` with `pitch`, then after 40 frames saves shot `name`.
fn look(world: &mut World, (feet, at, pitch): (DVec3, DVec3, f32), held: u32, name: &str) {
    if held == 1 {
        stand(world, feet, at, pitch);
    }
    if held == 400 {
        count(world, name);
        shot(world, name);
    }
}

/// A shaft, a tunnel under a roof, a pick at the floor of the shaft and the seam: shots `v01` to `v04`.
pub fn play_dig(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        notes.play.start(frame);
        noon(world);
        view(world, ViewMode::Third, ViewMode::First);
        let pit = site(world);
        world.insert_resource(pit);
    }
    let pit = *world.resource::<Pit>();
    let Pit {
        shaft,
        mouth,
        side,
        ahead,
    } = pit;
    let play = &mut notes.play;
    let held = play.held(frame);
    let done = match play.step {
        0 if held == 2 && !dig_all(world, pit) => {
            return gave_up(
                world,
                STAGE,
                "a carve came near a cube face edge and was refused",
            );
        }
        0 => held >= 400,
        1 => {
            look(
                world,
                (shaft + side * 4.0, ground(world, shaft, -4.0), -0.7),
                held,
                "v01-shaft",
            );
            held >= 401
        }
        2 => {
            let (from, at) = (
                ground(world, mouth - ahead * 3.0, 0.0),
                ground(world, mouth + ahead * 6.0, -2.5),
            );
            look(world, (from, at, -0.2), held, "v02-tunnel-roof");
            held >= 401
        }
        3 => {
            pick_floor(world, pit, held);
            held >= 401
        }
        4 => {
            let edge = ground(world, shaft + side * 6.0, 0.0);
            look(world, (edge + side * 5.0, edge, -0.4), held, "v04-seam-5m");
            held >= 401
        }
        5 => {
            let hand = shaft - ahead * 10.0;
            let from = ground(world, hand + side * 2.5, 0.0);
            look(
                world,
                (from, ground(world, hand, -1.0), -0.9),
                held,
                "v05-hand-pit",
            );
            held >= 401
        }
        6 => {
            shaped(world, pit, held, DigMode::Block);
            held >= 401
        }
        7 => {
            shaped(world, pit, held, DigMode::Level);
            held >= 401
        }
        _ => {
            *world.resource_mut::<Digging>() = Digging::default();
            world.remove_resource::<Pit>();
            tidy(world);
            return Act::Next;
        }
    };
    if done {
        play.next(frame);
    }
    Act::Wait
}
