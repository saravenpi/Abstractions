//! The globs of a spit: balls of the spit of the animal, thrown from its mouth. Each flies on its arc
//! in the frame of the animal ([`super::boss_arc`]), is drawn as large as what it hits with, strikes
//! the robot only when it touches it, and ends in a splash on the ground it meets, a hill included.
//! It glows a little whatever its colour and trails a streak of itself, so it reads in flight.

use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss_arc::{STEP, fly, force, hits};
use super::boss_dust::{Burst, count, throw, thud};
use super::tune::{FLECKS, GLOB_FAN, GLOB_GLOW, GLOB_LIFE, SPLASH_REACH, TAIL};
use crate::audio::Impact;
use crate::avatar::blow::Blow;
use crate::effects::{Fling, Quake, Shock};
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

/// Marks the trail of a glob: the ball of the glob stretched behind it along its flight.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tail;

/// What a glob that ends writes to, and the setting that asks for less motion.
#[derive(SystemParam)]
pub struct Ends<'w> {
    blows: MessageWriter<'w, Blow>,
    sounds: MessageWriter<'w, Impact>,
    flings: MessageWriter<'w, Fling>,
    quakes: MessageWriter<'w, Quake>,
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
    let [mat, trail] = looks(materials, (colour, glow));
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
        let ball = commands
            .spawn((look, Transform::default(), Visibility::default(), marks))
            .id();
        tail(commands, ball, (mesh.clone(), trail.clone()));
    }
}

/// Returns the materials of a glob of `colour` that glows by `glow`: the ball, shining and lit, that
/// glows a little even from an animal with no gland so it reads against any ground, and its trail,
/// unlit and translucent.
fn looks(
    materials: &mut Assets<StandardMaterial>,
    (colour, glow): ([f32; 3], f32),
) -> [Handle<StandardMaterial>; 2] {
    let lit = LinearRgba::rgb(colour[0], colour[1], colour[2]);
    let ball = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(lit),
        emissive: lit * (GLOB_GLOW + 4.0 * glow),
        perceptual_roughness: 0.15,
        ..default()
    });
    let trail = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(colour[0], colour[1], colour[2], TAIL.1)),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    [ball, trail]
}

/// Spawns the trail of the glob `ball` as its child: its own `mesh` in the trail material, shaped
/// each frame by [`tails`].
fn tail(
    commands: &mut Commands,
    ball: Entity,
    (mesh, trail): (Handle<Mesh>, Handle<StandardMaterial>),
) {
    commands.spawn((
        Tail,
        Mesh3d(mesh),
        MeshMaterial3d(trail),
        Transform::from_scale(Vec3::ZERO),
        Visibility::default(),
        NotShadowCaster,
        ChildOf(ball),
    ));
}

/// Stretches the trail of every glob behind it along its flight, as long as [`TAIL`] seconds of it
/// and at least the ball across.
pub fn tails(
    globs: Query<(&BossProjectile, &Children)>,
    mut trails: Query<&mut Transform, With<Tail>>,
) {
    for (glob, children) in &globs {
        let back = -glob.vel.normalize_or(Vec3::NEG_Y);
        let long = (glob.vel.length() * TAIL.0).max(2.0 * glob.radius);
        let shape = Transform {
            translation: back * 0.5 * long,
            rotation: Quat::from_rotation_arc(Vec3::Z, back),
            scale: Vec3::new(0.8, 0.8, 0.5 * long / glob.radius.max(1e-3)),
        };
        for child in children {
            if let Ok(mut place) = trails.get_mut(*child) {
                *place = shape;
            }
        }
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
    splash(out, (at, turn * Vec3::Y), glob);
}

/// Throws the splash of `glob` from `at`, whose up is `up`: drops of its spit, and the star and the
/// ring of it on the ground.
fn splash(out: &mut Ends, (at, up): (Vec3, Vec3), glob: &BossProjectile) {
    let drops = Burst {
        at,
        up,
        speed: 0.3 * glob.vel.length(),
        radius: 0.25 * glob.radius,
        colour: glob.colour,
        wet: true,
    };
    let calm = out.settings.as_deref();
    let calm = calm.is_some_and(|settings| settings.gameplay.reduce_motion);
    throw(&mut out.flings, &drops, count(FLECKS.2, calm));
    out.quakes.write(Quake {
        at,
        up,
        size: SPLASH_REACH * glob.radius,
        colour: glob.colour,
        shock: Shock::Splash,
    });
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
