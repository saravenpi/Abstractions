//! The bolts of a boss barrage: glowing balls thrown from its head on an arc that ends where the robot
//! stood. A bolt falls under the gravity of the planet, in the frame of the boss, strikes the robot
//! only when the ball itself touches it, and ends on the ground.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::touch::{Rod, apart, standing};
use super::tune::{BOLT, BOLT_FAN};
use crate::audio::{Body, Impact, Outer};
use crate::avatar::blow::Blow;
use crate::fauna::place::Spot;
use crate::fauna::tune::MAX_STEP;
use crate::life::Reaction;
use crate::player::Player;
use crate::screens::Screen;
use crate::space::{Anchor, Placed};
use crate::world::Terrain;

/// Arcing bioluminescent bolt fired by a boss [`super::boss::BossSpecial::BioBarrage`].
#[derive(Component, Debug, Clone, Copy)]
pub struct BossProjectile {
    /// The flat frame it flies in, the frame of the boss.
    pub spot: Spot,
    /// Its place in that frame.
    pub at: Vec3,
    /// Its velocity in that frame, metres per second.
    pub vel: Vec3,
    /// Gravity that bends its arc, in metres per second squared.
    pub gravity: f32,
    /// Seconds elapsed since launch.
    pub age: f32,
    /// Impact energy in joules.
    pub joules: f32,
    /// Impact momentum in kg·m/s.
    pub momentum: f32,
}

/// Returns the emissive tint for a boss projectile from the species' tissue `reaction`.
fn reaction_colour(reaction: Reaction) -> (Color, LinearRgba) {
    match reaction {
        Reaction::Acid => (
            Color::srgb(0.3, 0.95, 0.2),
            LinearRgba::new(0.6, 5.0, 0.3, 1.0),
        ),
        Reaction::Venom => (
            Color::srgb(0.75, 0.2, 0.95),
            LinearRgba::new(3.5, 0.4, 5.0, 1.0),
        ),
        Reaction::Charge => (
            Color::srgb(0.2, 0.85, 1.0),
            LinearRgba::new(0.4, 3.8, 5.5, 1.0),
        ),
        Reaction::Inert => (
            Color::srgb(1.0, 0.25, 0.12),
            LinearRgba::new(5.5, 0.9, 0.3, 1.0),
        ),
    }
}

/// Returns the velocity that throws a bolt from `from` to land on `to` under `gravity`, flying at
/// [`BOLT`] metres per second along the ground, all in one flat frame.
pub fn lob(from: Vec3, to: Vec3, gravity: f32) -> Vec3 {
    let gap = to - from;
    let secs = (gap.xz().length() / BOLT.1).max(0.4);
    Vec3::new(
        gap.x / secs,
        gap.y / secs + 0.5 * gravity * secs,
        gap.z / secs,
    )
}

/// Spawns `count` glowing bolts in the frame `spot`, thrown from `from` and fanned about the arc that
/// lands on `to`, under `gravity`, tinted by `reaction` and as heavy as a body of `mass` throws.
pub(super) fn spawn_barrage(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    (spot, from, to): (Spot, Vec3, Vec3),
    (count, reaction, mass, gravity): (usize, Reaction, f32, f32),
) {
    let (base, emissive) = reaction_colour(reaction);
    let mesh = meshes.add(Sphere::new(BOLT.0));
    let mat = materials.add(StandardMaterial {
        base_color: base,
        emissive,
        unlit: true,
        ..default()
    });
    let aimed = lob(from, to, gravity);
    let mid = (count as f32 - 1.0) * 0.5;
    for i in 0..count {
        let bolt = BossProjectile {
            spot,
            at: from,
            vel: Quat::from_rotation_y((i as f32 - mid) * BOLT_FAN) * aimed,
            gravity,
            age: 0.0,
            joules: (120.0 + 0.008 * mass).clamp(120.0, 480.0),
            momentum: (60.0 + 0.004 * mass).clamp(60.0, 240.0),
        };
        let placed = Placed {
            pos: spot.planet(from),
            rot: spot.rot,
        };
        let look = (Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()));
        let marks = (bolt, placed, DespawnOnEnter(Screen::Title));
        commands.spawn((look, Transform::default(), Visibility::default(), marks));
    }
}

/// Emits a heavy impact sound at `at` with `joules`.
pub(super) fn rumble(sounds: &mut MessageWriter<Impact>, at: Vec3, joules: f32) {
    sounds.write(Impact {
        at,
        joules,
        cut: false,
        outer: Outer::RobotPlate,
        struck: Body {
            stiffness: 180.0,
            mass: 80.0,
        },
        tool: Body {
            stiffness: 40.0,
            mass: 400.0,
        },
        deflected: false,
    });
}

/// Returns true when the ball of a bolt that flew from `was` to `now` this frame touched a robot whose
/// middle is at `robot`, all in the frame of the bolt.
pub fn bolt_hits(was: Vec3, now: Vec3, robot: Vec3) -> bool {
    let flown = Rod {
        from: was,
        to: now,
        radius: BOLT.0,
    };
    apart(&flown, &standing(robot)) <= 0.0
}

/// Moves `bolt` on `dt` seconds along its arc and returns where it was.
fn fly(bolt: &mut BossProjectile, dt: f32) -> Vec3 {
    let (was, pull) = (bolt.at, bolt.gravity * dt);
    bolt.age += dt;
    bolt.vel.y -= pull;
    bolt.at = was + bolt.vel * dt;
    was
}

/// Flies every [`BossProjectile`] on its arc, sends its blow when its ball touches the local robot,
/// and takes it away once it hit, met the ground or grew old.
pub fn tick_projectiles(
    mut commands: Commands,
    (time, terrain, anchor): (Res<Time>, Res<Terrain>, Res<Anchor>),
    robot: Query<&Transform, With<Player>>,
    mut bolts: Query<(Entity, &mut BossProjectile, &mut Placed)>,
    (mut blows, mut sounds): (MessageWriter<Blow>, MessageWriter<Impact>),
) {
    let dt = time.delta_secs().min(MAX_STEP);
    let robot = robot.single().ok().map(|t| anchor.to_frame(t.translation));
    for (entity, mut bolt, mut placed) in &mut bolts {
        let (spot, was) = (bolt.spot, fly(&mut bolt, dt));
        placed.pos = spot.planet(bolt.at);
        let render = anchor.to_render(placed.pos);
        let hit = robot.is_some_and(|r| bolt_hits(was, bolt.at, spot.local(r)));
        let landed = bolt.at.y <= spot.ground(&terrain, bolt.at.xz());
        let way = anchor.rotation_to_render(spot.rot) * bolt.vel.normalize_or(Vec3::NEG_Y);
        if hit {
            blows.write(Blow {
                at: render,
                joules: bolt.joules,
                cut: false,
                dir: way,
                momentum: bolt.momentum,
            });
        }
        if hit || landed {
            rumble(&mut sounds, render, bolt.joules);
        }
        if hit || landed || bolt.age >= BOLT.2 {
            commands.entity(entity).despawn();
        }
    }
}
