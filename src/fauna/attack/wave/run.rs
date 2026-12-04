//! How a ring of dust runs: out over its ground at its speed, striking the robot its crest passes, until
//! it dies at its reach. In a cave its ground is the floor of the chamber of the animal that stomped.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::super::boss_fx::chamber;
use super::super::tune::{SLAM, WAVE_HIGH, WAVE_LEFT, WAVE_SPEED, WAVE_WIDTH};
use super::{Shock, Wave, lay};
use crate::avatar::blow::Blow;
use crate::fauna::cave::floor_or;
use crate::fauna::ground::Heights;
use crate::fauna::shelter::Struck;
use crate::fauna::tune::MAX_STEP;
use crate::player::{BODY_LENGTH, BODY_RADIUS};
use crate::space::Anchor;
use crate::world::{Chunks, Terrain};

/// Returns true when `wave`, whose crest was `was` metres out a frame ago, passes over a robot whose
/// middle is at `robot` in its frame, standing over ground `floor` high: the ridge, as wide as it is
/// drawn, crosses the body of the robot, and the soles of the robot are not over its crest.
pub fn passes(wave: &Wave, was: f32, robot: Vec3, floor: f32) -> bool {
    let out = robot.xz().distance(wave.centre);
    let band = WAVE_WIDTH + BODY_RADIUS;
    let soles = robot.y - 0.5 * BODY_LENGTH - BODY_RADIUS;
    out >= was - band && out <= wave.radius + band && soles - floor <= WAVE_HIGH
}

/// Returns the share of the shake of a stomp left where the crest of `wave` is now: all of it at the
/// feet, falling evenly to [`WAVE_LEFT`] where the ring dies.
pub fn left(wave: &Wave) -> f32 {
    let gone = (wave.radius / wave.reach.max(1e-3)).clamp(0.0, 1.0);
    1.0 - (1.0 - WAVE_LEFT) * gone
}

/// Sends the blow of `wave` to the robot at render position `robot` when its crest, `was` metres out
/// a frame ago, passes it on `ground`, with the share of the shake left there. A wave strikes once.
fn strike(
    (anchor, blows): (&Anchor, &mut Struck),
    wave: &mut Wave,
    (was, robot): (f32, Vec3),
    ground: &dyn Fn(Vec2) -> f32,
) {
    let local = wave.spot.local(anchor.to_frame(robot));
    if wave.struck || !passes(wave, was, local, ground(local.xz())) {
        return;
    }
    wave.struck = true;
    let centre = Vec3::new(wave.centre.x, local.y, wave.centre.y);
    let from = anchor.to_render(wave.spot.planet(centre));
    let up = anchor.rotation_to_render(wave.spot.rot) * Vec3::Y;
    let share = left(wave);
    blows.write(Blow {
        at: robot,
        joules: SLAM.0 * share,
        cut: false,
        dir: (robot - from).normalize_or(up),
        momentum: SLAM.1 * share,
        by: None,
        kind: crate::combat::Blow::Blast,
        parryable: false,
    });
}

/// Runs every wave out at [`WAVE_SPEED`], lays its ring on its ground again (the drawn terrain, or the
/// floor of the cave chamber of the animal that stomped), strikes the robot its crest passes, and
/// takes away a wave that reached its end.
pub fn spread(
    mut s: Shock,
    mut waves: Query<(Entity, &mut Wave, &Mesh3d)>,
    heights: Local<Heights>,
) {
    if s.terrain.is_changed() {
        heights.clear();
    }
    heights.regrid();
    let dt = s.time.delta_secs().min(MAX_STEP);
    let robot = s.robot.single().ok().map(|t| t.translation);
    let (terrain, chunks): (&Terrain, Option<&Chunks>) = (&s.terrain, s.chunks.as_deref());
    for (entity, mut wave, mesh) in &mut waves {
        let was = wave.radius;
        if was >= wave.reach {
            s.commands.entity(entity).despawn();
            continue;
        }
        wave.radius = was + WAVE_SPEED * dt;
        let (spot, cave) = (wave.spot, chamber(s.beasts.iter(), &wave.spot));
        let slant = spot.slant(terrain, wave.centre);
        let drawn = |x: f32, z: f32| heights.drawn(terrain, chunks, x, z);
        let surface = |at: Vec2| spot.ground_near(terrain, (&slant, at), drawn);
        let ground = |at: Vec2| floor_or(cave.as_ref(), at, surface);
        if let Some(mut mesh) = s.meshes.get_mut(&mesh.0) {
            lay(&mut mesh, &wave, &ground);
        }
        if let Some(robot) = robot {
            strike((&s.anchor, &mut s.blows), &mut wave, (was, robot), &ground);
        }
    }
}
