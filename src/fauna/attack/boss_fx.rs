//! The globs of a spit: balls of the spit of the animal, thrown from its mouth. Each flies on its arc
//! in the frame of the animal ([`super::boss_arc`]), is drawn as large as what it hits with, strikes
//! the robot only when it touches it, and ends in a splash on the ground it meets, a hill included.

use bevy::ecs::system::SystemParam;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss_arc::{STEP, fly, force, hits};
use super::boss_dust::{Burst, count, throw, thud};
use super::tune::{FLECKS, GLOB_FAN, GLOB_LIFE};
use crate::audio::Impact;
use crate::avatar::blow::Blow;
use crate::effects::Fling;
use crate::fauna::place::Spot;
use crate::fauna::tune::MAX_STEP;
use crate::life::blood::drag;
use crate::life::{Species, TissueKind};
use crate::player::Player;
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Placed};
use crate::wind::Thickness;
use crate::world::Terrain;

/// Linear RGB colour of the spit of an animal with no gland: pale and cloudy.
const SALIVA: [f32; 3] = [0.62, 0.66, 0.5];

/// One glob of spit in flight.
#[derive(Component, Debug, Clone, Copy)]
pub struct BossProjectile {
    /// The flat frame it flies in, the frame of the animal that spat.
    pub spot: Spot,
    /// Its place in that frame.
    pub at: Vec3,
    /// Its velocity in that frame, metres per second.
    pub vel: Vec3,
    /// Gravity that bends its arc, in metres per second squared.
    pub gravity: f32,
    /// Seconds since it left the mouth.
    pub age: f32,
    /// Steps of [`STEP`] seconds it flew so far. It flies in whole steps, whatever the frame rate, so
    /// its arc is the same on every machine and the one the animal aimed along.
    pub flown: u32,
    /// Its radius in metres: the ball drawn and the ball that hits are the same.
    pub radius: f32,
    /// Its linear RGB colour, which its splash keeps.
    pub colour: [f32; 3],
}

/// What a glob that ends writes to, and the setting that asks for less motion.
#[derive(SystemParam)]
pub struct Ends<'w> {
    blows: MessageWriter<'w, Blow>,
    sounds: MessageWriter<'w, Impact>,
    flings: MessageWriter<'w, Fling>,
    settings: Option<Res<'w, Persistent<Settings>>>,
}

/// Returns the linear RGB colour of the spit of `species` and how much it glows, 0 to 1: those of its
/// gland when it has one, so a spit glows only when the tissue that makes it does.
pub fn spit_of(species: &Species) -> ([f32; 3], f32) {
    let gland = species.tissues.iter().find(|t| t.kind == TissueKind::Gland);
    gland.map_or((SALIVA, 0.0), |t| (t.colour, t.glow))
}

/// Spawns `count` globs of `radius` metres in the frame `spot`, thrown from `from` with the velocity
/// `vel` and fanned about it, under `gravity`, in the colour and the glow `tint`.
pub(super) fn spawn_spit(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    (spot, from, vel): (Spot, Vec3, Vec3),
    (count, radius, gravity, (colour, glow)): (usize, f32, f32, ([f32; 3], f32)),
) {
    let mesh = meshes.add(Sphere::new(radius));
    let lit = LinearRgba::rgb(colour[0], colour[1], colour[2]);
    let mat = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(lit),
        emissive: lit * (4.0 * glow),
        perceptual_roughness: 0.15,
        ..default()
    });
    let mid = (count as f32 - 1.0) * 0.5;
    for i in 0..count {
        let glob = BossProjectile {
            spot,
            at: from,
            vel: Quat::from_rotation_y((i as f32 - mid) * GLOB_FAN) * vel,
            gravity,
            age: 0.0,
            flown: 0,
            radius,
            colour,
        };
        let placed = Placed {
            pos: spot.planet(from),
            rot: spot.rot,
        };
        let look = (Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()));
        let marks = (glob, placed, DespawnOnEnter(Screen::Title));
        commands.spawn((look, Transform::default(), Visibility::default(), marks));
    }
}

/// Ends `glob` where it is: its blow on the robot when it `hit` it, the wet sound of it, and a splash
/// of its own spit thrown up from there.
fn end(out: &mut Ends, anchor: &Anchor, glob: &BossProjectile, hit: bool) {
    let at = anchor.to_render(glob.spot.planet(glob.at));
    let turn = anchor.rotation_to_render(glob.spot.rot);
    let speed = glob.vel.length();
    let (joules, momentum) = force(glob.radius, speed);
    if hit {
        out.blows.write(Blow {
            at,
            joules,
            cut: false,
            dir: turn * glob.vel.normalize_or(Vec3::NEG_Y),
            momentum,
            by: None,
            kind: crate::combat::Blow::Spit,
        });
    }
    out.sounds.write(thud(at, joules, (momentum, true)));
    let splash = Burst {
        at,
        up: turn * Vec3::Y,
        speed: 0.3 * speed,
        radius: 0.25 * glob.radius,
        colour: glob.colour,
        wet: true,
    };
    let calm = out.settings.as_deref();
    let calm = calm.is_some_and(|settings| settings.gameplay.reduce_motion);
    throw(&mut out.flings, &splash, count(FLECKS.2, calm));
}

/// Flies every [`BossProjectile`] on its arc through the air of the planet, in steps of [`STEP`]
/// seconds and drawn between two steps where its velocity takes it, ends it on the local robot
/// when it touches it or on the ground it meets, and takes it away then, or once it grew old.
pub fn tick_projectiles(
    mut commands: Commands,
    (time, terrain, anchor, air): (Res<Time>, Res<Terrain>, Res<Anchor>, Option<Res<Thickness>>),
    robot: Query<&Transform, With<Player>>,
    mut globs: Query<(Entity, &mut BossProjectile, &mut Placed)>,
    mut out: Ends,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    let thick = air.map_or(1.0, |air| air.0);
    let robot = robot.single().ok().map(|t| anchor.to_frame(t.translation));
    for (entity, mut glob, mut placed) in &mut globs {
        let (spot, was) = (glob.spot, glob.at);
        let air = (glob.gravity, drag(glob.radius, thick));
        glob.age += dt;
        let due = (glob.age / STEP) as u32;
        for _ in glob.flown..due {
            (glob.at, glob.vel) = fly(glob.at, glob.vel, air, STEP);
        }
        glob.flown = due.max(glob.flown);
        let ahead = glob.vel * (glob.age - glob.flown as f32 * STEP);
        placed.pos = spot.planet(glob.at + ahead);
        let hit = robot.is_some_and(|r| hits((was, glob.at), spot.local(r), glob.radius));
        let landed = glob.at.y - glob.radius <= spot.ground(&terrain, glob.at.xz());
        if hit || landed {
            end(&mut out, &anchor, &glob, hit);
        }
        if hit || landed || glob.age >= GLOB_LIFE {
            commands.entity(entity).despawn();
        }
    }
}
