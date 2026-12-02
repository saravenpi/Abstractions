//! The three lights of a cave, without shadows, that breathe gently: the glow of its life, cool and
//! bright through ice, a dim ember red in a lava tube, the colour of its flora elsewhere.

use bevy::prelude::*;

use super::kind::CaveKind;
use super::plan::{CaveBiome, CavePlan};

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

/// Spawns 3 pooled non-shadow natural lights inside the cave (threshold, mid-tunnel, main chamber).
pub fn spawn_cave_lights(commands: &mut Commands, plan: &CavePlan, root: Entity) {
    let (color, gain) = tint(plan);
    let mid = plan.main_spine[plan.main_spine.len() / 2].pos;
    let first = plan.main_spine[1.min(plan.main_spine.len() - 1)].pos;
    let spots = [
        (first + Vec3::Y * 1.2, 6_500.0, 22.0, 0.0),
        (mid + Vec3::Y * 1.4, 9_500.0, 28.0, 2.1),
        (plan.chamber_center + Vec3::Y * 2.2, 16_000.0, 38.0, 4.2),
    ];
    for (pos, intensity, range, phase) in spots {
        commands.spawn((
            PointLight {
                color,
                intensity: intensity * gain,
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            CaveLight {
                base_intensity: intensity * gain,
                phase: phase + (plan.seed % 63) as f32 * 0.1,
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
