//! The lights of a cave, each shining from a glowing growth of its tunnel, a fungus, a crystal or a
//! vine, without shadows, that breathe gently: the glow of its life, cool and bright through ice, a dim
//! ember red in a lava tube, the colour of its flora elsewhere. A light without shadows shines through
//! rock, so each one stops short of the nearest ground: none lights the ground over a cave or a slope
//! beside it. The few nearest the camera cast shadows through a twin: see [`super::shade`].

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::flora::grow::{Growth, tended};
use super::flora::rest::Rock;
use super::flora::shroom::giant;
use super::kind::CaveKind;
use super::plan::{CaveBiome, CavePlan};
use super::shade::{Shadowed, Twin};
use super::tune::{COVER_SKIN, COVER_STEP, LIGHT, LIGHT_EVERY, LIGHT_LEAST, LIGHT_REACH};
use crate::world::Terrain;

/// One light of a cave, at the growth it shines from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    /// Where it shines from, in the frame of the cave.
    pub pos: Vec3,
    /// Half-width of the cave around it, in metres.
    pub wide: f32,
    /// Metres it reaches, short of the nearest ground.
    pub range: f32,
}

/// Breathing animation metadata for a pooled non-shadow cave light.
#[derive(Component, Debug, Clone, Copy)]
pub struct CaveLight {
    /// Base luminous intensity in lumens.
    pub base_intensity: f32,
    /// Seeded phase offset in radians.
    pub phase: f32,
}

/// Returns the colour of the lights of `plan` and the factor on their intensity.
fn tint(plan: &CavePlan) -> (Color, f32) {
    match (plan.kind, plan.biome) {
        (CaveKind::Ice, _) => (Color::srgb(0.70, 0.86, 1.0), 1.4),
        (CaveKind::LavaTube, _) => (Color::srgb(1.0, 0.46, 0.22), 0.7),
        (CaveKind::Crevice, _) => (Color::srgb(0.96, 0.84, 0.66), 0.8),
        (_, CaveBiome::BioluminescentGrotto) => (Color::srgb(0.32, 0.96, 0.82), 1.0),
        (_, CaveBiome::CrystalSpire) => (Color::srgb(0.76, 0.84, 1.0), 1.0),
        (_, CaveBiome::MycelialDepths) => (Color::srgb(0.98, 0.72, 0.36), 1.0),
    }
}

/// Returns where the light of `growth` shines from: under the cap of a fungus, where its gills glow, the
/// middle of a crystal spire, and the lower leaves of a vine.
pub fn glow_at(growth: &Growth) -> Vec3 {
    match *growth {
        Growth::Fungus { base, size } => giant(base, size).gills(),
        Growth::Crystal {
            base, axis, size, ..
        } => base + axis * (size.1 * 0.5),
        Growth::Vine { top, len, .. } => top - Vec3::Y * (len * 0.6),
    }
}

/// Returns where the lights of `plan` shine from and the half-width of the cave around each: the glowing
/// growth of one node in [`LIGHT_EVERY`] of its main tube that has one. A light is always an object at
/// its place, never a lamp hung in the air.
fn spots(plan: &CavePlan) -> Vec<(Vec3, f32)> {
    let tended = tended(&Rock::of(plan), plan);
    let every = tended.into_iter().step_by(LIGHT_EVERY);
    every
        .map(|(node, growth)| (glow_at(&growth), node.rx.max(node.ry)))
        .collect()
}

/// Returns the metres from `pos`, a place in the frame of a cave whose mouth is at chart position
/// `entry`, to the nearest ground of `terrain`, read out to `reach` metres: the rock over and beside it.
/// The ground is read on rings [`COVER_STEP`] metres apart, each read every [`COVER_STEP`] metres or
/// closer, and the rings stop once they lie further out than the nearest ground found.
pub(super) fn cover(terrain: &Terrain, entry: Vec2, pos: Vec3, reach: f32) -> f32 {
    let mut nearest = reach;
    let rings = (0..).map(|k| k as f32 * COVER_STEP);
    for r in rings.take_while(|r| *r < reach) {
        if r >= nearest {
            break;
        }
        let ways = ((TAU * r / COVER_STEP).ceil() as usize).max(1);
        for k in 0..ways {
            let at = entry + pos.xz() + Vec2::from_angle(TAU * k as f32 / ways as f32) * r;
            let rise = terrain.height(at.x, at.y) - pos.y;
            nearest = nearest.min(Vec2::new(r, rise).length());
        }
    }
    nearest
}

/// Returns the lights of `plan`, laid out in `terrain`: one at each of its spots, reaching
/// [`LIGHT_REACH`] times the half-width of the cave around it but stopping [`COVER_SKIN`] metres short
/// of the nearest ground, as [`cover`] reads it. A spot under rock too thin for a light to reach
/// [`LIGHT_LEAST`] metres has none.
pub fn lamps(terrain: &Terrain, plan: &CavePlan) -> Vec<Lamp> {
    let lamp = |(pos, wide): (Vec3, f32)| {
        let reach = wide * LIGHT_REACH;
        let rock = cover(terrain, plan.entry_xz, pos, reach + COVER_SKIN);
        let range = reach.min(rock - COVER_SKIN);
        (range >= LIGHT_LEAST).then_some(Lamp { pos, wide, range })
    };
    spots(plan).into_iter().filter_map(lamp).collect()
}

/// Returns the lumens `lamp` of the cave of `plan` gives: [`LIGHT`] for the square of the half-width of
/// the cave around it, so a wide chamber and a narrow tunnel show their walls alike, times the factor of
/// the kind of the cave.
pub fn lumens(plan: &CavePlan, lamp: &Lamp) -> f32 {
    LIGHT * lamp.wide * lamp.wide * tint(plan).1
}

/// Spawns the lights `lamps` of the cave of `plan` under `root`, without shadows: each gives its
/// [`lumens`] and reaches as far as its lamp says.
pub fn spawn_cave_lights(commands: &mut Commands, plan: &CavePlan, lamps: &[Lamp], root: Entity) {
    let (color, _) = tint(plan);
    for (k, lamp) in lamps.iter().enumerate() {
        let intensity = lumens(plan, lamp);
        commands.spawn((
            PointLight {
                color,
                intensity,
                range: lamp.range,
                shadow_maps_enabled: false,
                ..default()
            },
            CaveLight {
                base_intensity: intensity,
                phase: k as f32 * 2.1 + (plan.seed % 63) as f32 * 0.1,
            },
            Transform::from_translation(lamp.pos),
            ChildOf(root),
        ));
    }
}

/// Gently pulses active cave point lights for living bioluminescent ambience. A light handing over to
/// its twin with shadows keeps the share the twin does not give, so the two together give the light
/// of one.
pub fn pulse_cave_lights(
    time: Res<Time>,
    mut lights: Query<(&CaveLight, Option<&Shadowed>, &mut PointLight), Without<Twin>>,
    mut twins: Query<&mut PointLight, With<Twin>>,
) {
    let t = time.elapsed_secs();
    for (cfg, shadowed, mut light) in &mut lights {
        let pulsed = cfg.base_intensity * (0.86 + 0.14 * (t * 1.35 + cfg.phase).sin());
        let share = shadowed.map_or(0.0, |shadowed| shadowed.share);
        light.intensity = pulsed * (1.0 - share);
        let twin = shadowed.and_then(|shadowed| shadowed.twin);
        if let Some(mut twin) = twin.and_then(|twin| twins.get_mut(twin).ok()) {
            twin.intensity = pulsed * share;
        }
    }
}
