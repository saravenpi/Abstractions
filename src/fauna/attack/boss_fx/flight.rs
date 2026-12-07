//! The flight of a glob of spit: on its arc in whole steps, drawn stretched along its way, trailing a
//! ribbon and shedding drops, until it meets the robot, a solid in its way or its ground.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::meet::{Met, on_ground, on_solid};
use super::puddle::pool;
use super::splash::{Ends, drop, end};
use super::tune::{BLUR, LOOK_AHEAD, SHED};
use super::{BossProjectile, chamber, floor};
use crate::effects::Trail;
use crate::fauna::attack::boss_arc::{STEP, fly, hits};
use crate::fauna::attack::tune::GLOB_LIFE;
use crate::fauna::beast::Beast;
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::tune::MAX_STEP;
use crate::life::blood::drag;
use crate::player::Player;
use crate::space::{Anchor, Placed};
use crate::wind::Thickness;
use crate::world::{NOT_ANIMALS, Terrain};

/// What a glob flies through: the clock, the ground, the frame, the air and the animals, whose caves
/// give the floor a glob lands on.
#[derive(SystemParam)]
pub struct Flight<'w, 's> {
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    air: Option<Res<'w, Thickness>>,
    beasts: Query<'w, 's, &'static Beast>,
}

/// The globs in flight, with their pose, their drawn shape and their trail.
type Globs<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut BossProjectile,
        &'static mut Placed,
        &'static mut Transform,
        &'static mut Trail,
    ),
    Without<Player>,
>;

/// Flies every [`BossProjectile`] through the air of the planet in steps of [`STEP`] seconds, draws it
/// stretched where its velocity takes it between two steps, pushes its trail and sheds its drops,
/// ends it on the robot it touches or the surface it meets, leaving a puddle on the ground, and takes
/// it away then or once old.
pub fn tick_projectiles(
    mut commands: Commands,
    world: Flight,
    robot: Query<&Transform, (With<Player>, Without<BossProjectile>)>,
    mut globs: Globs,
    mut out: Ends,
) {
    let dt = world.time.delta_secs().min(MAX_STEP);
    let thick = world.air.as_deref().map_or(1.0, |air| air.0);
    let robot = robot
        .single()
        .ok()
        .map(|t| world.anchor.to_frame(t.translation));
    for (entity, mut glob, mut placed, mut shape, mut trail) in &mut globs {
        let was = glob.at;
        step(&mut glob, dt, thick);
        let cave = chamber(world.beasts.iter(), &glob.spot);
        *placed = pose(&glob);
        shape.scale = stretch(&glob);
        trail.push(placed.pos);
        shed(&mut out, &world.anchor, &mut glob, (dt, cave.as_ref()));
        let hit = robot.is_some_and(|r| hits((was, glob.at), glob.spot.local(r), glob.radius));
        let met = meets(&world.terrain, &glob, (was, cave.as_ref()));
        if let Some(met) = met.or(hit.then(|| struck(&glob))) {
            end(&mut out, (&world.anchor, cave.as_ref()), &glob, (hit, met));
            pool(&mut commands, &glob, (met, hit));
        }
        if hit || met.is_some() || glob.age >= GLOB_LIFE {
            commands.entity(entity).despawn();
        }
    }
}

/// Ages `glob` by `dt` and flies it the whole steps that time owes it, in air `thick` times that of
/// Earth.
fn step(glob: &mut BossProjectile, dt: f32, thick: f32) {
    let air = (glob.gravity, drag(glob.radius, thick));
    glob.age += dt;
    let due = (glob.age / STEP) as u32;
    for _ in glob.flown..due {
        (glob.at, glob.vel) = fly(glob.at, glob.vel, air, STEP);
    }
    glob.flown = due.max(glob.flown);
}

/// Returns the pose `glob` is drawn at: where its velocity takes it past its last step, its long axis
/// along its way.
fn pose(glob: &BossProjectile) -> Placed {
    let ahead = glob.vel * (glob.age - glob.flown as f32 * STEP);
    let way = Quat::from_rotation_arc(Vec3::Z, glob.vel.normalize_or(Vec3::NEG_Y));
    Placed {
        pos: glob.spot.planet(glob.at + ahead),
        rot: glob.spot.rot * way.as_dquat(),
    }
}

/// Returns the scale of the unit ball that draws `glob`: its radius across, and along its way as long
/// as the eye smears it over [`BLUR`] seconds.
fn stretch(glob: &BossProjectile) -> Vec3 {
    let r = glob.radius;
    Vec3::new(r, r, r + 0.5 * BLUR * glob.vel.length())
}

/// Returns where `glob`, which flew here from `was`, meets a surface: the solid the look ahead found
/// in its way, or its ground, the floor of `cave` when the animal that spat lives in one.
fn meets(
    terrain: &Terrain,
    glob: &BossProjectile,
    (was, cave): (Vec3, Option<&CaveBound>),
) -> Option<Met> {
    let surface = |at: Vec2| glob.spot.ground(terrain, at);
    let ground = |at: Vec2| floor_or(cave, at, surface);
    let path = (was, glob.at);
    let wall = glob
        .wall
        .and_then(|plane| on_solid(path, glob.radius, plane));
    wall.or_else(|| on_ground(path, glob.radius, &ground))
}

/// Returns where `glob` meets the robot it struck: its own place, facing back along its way.
fn struck(glob: &BossProjectile) -> Met {
    Met {
        at: glob.at,
        normal: -glob.vel.normalize_or(Vec3::NEG_Y),
    }
}

/// Sheds a drop off the back of `glob` every [`SHED`] seconds of the `dt` that passed, three times
/// fewer when less motion is asked; it falls to the floor of `cave` when the animal lives in one.
fn shed(
    out: &mut Ends,
    anchor: &Anchor,
    glob: &mut BossProjectile,
    (dt, cave): (f32, Option<&CaveBound>),
) {
    glob.shed -= dt;
    if glob.shed > 0.0 {
        return;
    }
    glob.shed += if out.calm() { 3.0 * SHED } else { SHED };
    let ground = cave.map(|cave| floor::rendered(cave, &glob.spot, anchor));
    out.flings.write(drop(anchor, glob, ground));
}

/// Looks along the flight of every glob for the first solid in its way this frame, a rock, a trunk or
/// the wall of a cave, and keeps its surface on the glob in its frame, or nothing when the way is clear.
pub fn walls(
    (anchor, time): (Res<Anchor>, Res<Time>),
    query: SpatialQuery,
    player: Query<Entity, With<Player>>,
    mut globs: Query<&mut BossProjectile>,
) {
    let me = player.single().ok();
    let filter = SpatialQueryFilter::from_mask(NOT_ANIMALS);
    let solid = |e: Entity| Some(e) != me;
    let dt = time.delta_secs().min(MAX_STEP);
    for mut glob in &mut globs {
        let (spot, turn) = (glob.spot, anchor.rotation_to_render(glob.spot.rot));
        let origin = anchor.to_render(spot.planet(glob.at));
        let far = glob.vel.length() * dt + LOOK_AHEAD + glob.radius;
        let hit = Dir3::new(turn * glob.vel).ok().and_then(|way| {
            query
                .cast_ray_predicate(origin, way, far, true, &filter, &solid)
                .map(|h| (way, h))
        });
        glob.wall = hit.map(|(way, h)| {
            let point = origin + *way * h.distance;
            (
                spot.local(anchor.to_frame(point)),
                turn.inverse() * h.normal,
            )
        });
    }
}
