//! The lights of a cave, hung along its tunnel and in its alcoves, without shadows, that breathe
//! gently: the glow of its life, cool and bright through ice, a dim ember red in a lava tube, the colour
//! of its flora elsewhere.

use bevy::prelude::*;

use super::kind::CaveKind;
use super::plan::{CaveBiome, CavePlan};
use super::tune::{LIGHT, LIGHT_EVERY, LIGHT_REACH};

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

/// Returns where the lights of `plan` hang and the half-width of the cave around each: one every
/// [`LIGHT_EVERY`] rings of the main tunnel from its second ring, a third of the way up to the roof, and
/// one before the end of each alcove.
fn spots(plan: &CavePlan) -> Vec<(Vec3, f32)> {
    let main = plan.main_spine.iter().skip(1).step_by(LIGHT_EVERY);
    let ends = plan
        .alcoves
        .iter()
        .filter_map(|a| a.spine.iter().rev().nth(1));
    main.chain(ends)
        .map(|ring| (ring.pos + Vec3::Y * ring.ry * 0.3, ring.rx.max(ring.ry)))
        .collect()
}

/// Spawns the lights of the cave of `plan` under `root`, without shadows: each gives [`LIGHT`] lumens
/// for the square of the half-width of the cave around it, so a wide chamber and a narrow tunnel show
/// their walls alike, and reaches [`LIGHT_REACH`] times that half-width.
pub fn spawn_cave_lights(commands: &mut Commands, plan: &CavePlan, root: Entity) {
    let (color, gain) = tint(plan);
    for (k, (pos, wide)) in spots(plan).into_iter().enumerate() {
        let intensity = LIGHT * wide * wide * gain;
        commands.spawn((
            PointLight {
                color,
                intensity,
                range: wide * LIGHT_REACH,
                shadow_maps_enabled: false,
                ..default()
            },
            CaveLight {
                base_intensity: intensity,
                phase: k as f32 * 2.1 + (plan.seed % 63) as f32 * 0.1,
            },
            Transform::from_translation(pos),
            ChildOf(root),
        ));
    }
}

/// Gently pulses active cave point lights for living bioluminescent ambience.
pub fn pulse_cave_lights(time: Res<Time>, mut lights: Query<(&CaveLight, &mut PointLight)>) {
    let t = time.elapsed_secs();
    for (cfg, mut light) in &mut lights {
        light.intensity = cfg.base_intensity * (0.86 + 0.14 * (t * 1.35 + cfg.phase).sin());
    }
}
