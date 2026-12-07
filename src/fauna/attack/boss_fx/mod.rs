//! The globs of a spit: balls of the spit of the animal, thrown from its mouth. Each flies on its arc
//! in the frame of the animal ([`super::boss_arc`]), is drawn as large as what it hits with, glossy
//! and stretched along its flight by its speed, trails a soft ribbon of itself and sheds drops that
//! fall away under gravity. It strikes the robot only when it touches it, and ends in a splash on what
//! it meets: the ground (a hill, or the floor of the cave chamber the animal lives in), or a solid in
//! its way (a rock, a trunk, a cave wall). The splash throws drops off that surface and leaves a wet
//! mark on it.
//!
//! Every glob shares one mesh; its drops are flecks and its trail and mark soft sprites of the pools of
//! `crate::effects`.

mod flight;
mod floor;
mod meet;
mod puddle;
mod splash;
#[cfg(test)]
mod tests_meet;
mod tune;

use bevy::asset::uuid_handle;
use bevy::prelude::*;

pub use flight::{tick_projectiles, walls};
pub use floor::chamber;
pub(super) use floor::plane;
#[cfg(test)]
pub(super) use puddle::{Puddle, wets};
pub(super) use tune::CAVE_DUST;

use self::tune::TRAIL_WIDE;
use super::tune::GLOB_GLOW;
use crate::effects::Trail;
use crate::fauna::place::Spot;
use crate::life::{Species, TissueKind};
use crate::screens::Screen;
use crate::space::Placed;

/// Linear RGB colour of the spit of an animal with no gland: pale and cloudy.
const SALIVA: [f32; 3] = [0.62, 0.66, 0.5];

/// The one mesh every glob is drawn with: a ball a metre in radius, scaled to the glob.
const GLOB_MESH: Handle<Mesh> = uuid_handle!("2f6c3e1a-8d4b-4a7e-9c51-7b0e6d2a94f3");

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
    /// Steps of [`super::boss_arc::STEP`] seconds it flew so far. It flies in whole steps, whatever
    /// the frame rate, so its arc is the same on every machine and the one the animal aimed along.
    pub flown: u32,
    /// Its radius in metres: the ball drawn and the ball that hits are the same.
    pub radius: f32,
    /// Its linear RGB colour, which its splash keeps.
    pub colour: [f32; 3],
    /// The surface of the first solid in its way, a point of it and its unit normal in its frame, as
    /// the last look ahead found it.
    pub wall: Option<(Vec3, Vec3)>,
    /// Seconds until it sheds its next drop.
    pub shed: f32,
}

/// Registers the puddles of spit, which burn a robot standing in them while the game plays.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        puddle::soak
            .run_if(any_with_component::<puddle::Puddle>)
            .run_if(crate::screens::playing),
    );
}

/// Returns the linear RGB colour of the spit of `species` and how much it glows, 0 to 1: those of its
/// gland when it has one, so a spit glows only when the tissue that makes it does.
pub fn spit_of(species: &Species) -> ([f32; 3], f32) {
    let gland = species.tissues.iter().find(|t| t.kind == TissueKind::Gland);
    gland.map_or((SALIVA, 0.0), |t| (t.colour, t.glow))
}

/// Spawns one glob of `radius` metres in the frame `spot` for each velocity of `throws`, all thrown
/// from `from`, under `gravity`, in the colour and the glow `tint`. They share the one glob mesh, made
/// the first time, and one material.
pub(super) fn spawn_spit(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    (spot, from, throws): (Spot, Vec3, &[Vec3]),
    (radius, gravity, (colour, glow)): (f32, f32, ([f32; 3], f32)),
) {
    if !meshes.contains(&GLOB_MESH) {
        let _ = meshes.insert(&GLOB_MESH, Sphere::new(1.0).mesh().uv(16, 12));
    }
    let ball = look(materials, (colour, glow));
    for vel in throws {
        let glob = thrown((spot, from, *vel), (radius, gravity, colour));
        let drawn = (Mesh3d(GLOB_MESH), MeshMaterial3d(ball.clone()));
        commands.spawn((glob, drawn, DespawnOnEnter(Screen::Title)));
    }
}

/// Returns a glob of `radius` metres thrown in the frame `spot` from `from` at `vel`, under `gravity`,
/// in `colour`, before its first step: its flight, its pose, its trail and its ball of that radius.
fn thrown(
    (spot, from, vel): (Spot, Vec3, Vec3),
    (radius, gravity, colour): (f32, f32, [f32; 3]),
) -> impl Bundle {
    let glob = BossProjectile {
        spot,
        at: from,
        vel,
        gravity,
        age: 0.0,
        flown: 0,
        radius,
        colour,
        wall: None,
        shed: 0.0,
    };
    let placed = Placed {
        pos: spot.planet(from),
        rot: spot.rot,
    };
    let trail = Trail::new(TRAIL_WIDE * radius, colour);
    let shape = (
        Transform::from_scale(Vec3::splat(radius)),
        Visibility::default(),
    );
    (glob, placed, trail, shape)
}

/// Returns the material of a glob of `colour` that glows by `glow`: wet and glossy, lit as anything
/// is, and glowing a little even with no gland so it reads against any ground.
fn look(
    materials: &mut Assets<StandardMaterial>,
    (colour, glow): ([f32; 3], f32),
) -> Handle<StandardMaterial> {
    let lit = LinearRgba::rgb(colour[0], colour[1], colour[2]);
    materials.add(StandardMaterial {
        base_color: Color::LinearRgba(lit),
        emissive: lit * (GLOB_GLOW + 4.0 * glow),
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.05,
        ..default()
    })
}
