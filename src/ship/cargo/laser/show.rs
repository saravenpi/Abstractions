//! What the laser looks like. The infrared beam itself is unseen: what shows is the green pilot
//! beam that rides it, a thin line only where air scatters its light, and the glow of the melt and
//! the flakes at the spot, a real light there with the power the rock gives off as light.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::Laser;
use super::tune::{GLOW, PILOT};
use crate::render::incandescence;
use crate::screens::Screen;
use crate::ship::drag::{SEA_DENSITY, density};
use crate::ship::sky::Skies;
use crate::ship::telemetry::ShipTelemetry;

/// The green line of the pilot beam.
#[derive(Component, Debug, Clone, Copy)]
pub struct Pilot;

/// The glow at the spot the beam works.
#[derive(Component, Debug, Clone, Copy)]
pub struct Spot;

/// Linear green of the 532 nm pilot beam.
const GREEN: (f32, f32, f32) = (0.1, 1.0, 0.2);

/// Least change of the share of air for which the line of the pilot beam is drawn again.
const STEP: f32 = 0.02;

/// Returns the share of the air at sea level the ship flies in, from 0 to 1: how much of the pilot
/// beam the air scatters toward the eye.
fn haze(skies: &Skies, telemetry: &ShipTelemetry) -> f32 {
    let thick = skies.planet().map_or(0.0, |planet| {
        density(planet, telemetry.altitude_sea) / SEA_DENSITY
    });
    (thick as f32).clamp(0.0, 1.0)
}

/// Spawns the line of the pilot beam and the glow of the spot, both hidden until the laser fires.
pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let look = StandardMaterial {
        base_color: Color::linear_rgba(GREEN.0, GREEN.1, GREEN.2, 0.0),
        emissive: LinearRgba::rgb(GREEN.0, GREEN.1, GREEN.2),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    };
    commands.spawn((
        Pilot,
        Mesh3d(meshes.add(Cylinder::new(PILOT, 1.0))),
        MeshMaterial3d(materials.add(look)),
        NotShadowCaster,
        Visibility::Hidden,
        DespawnOnExit(Screen::Gameplay),
    ));
    let [red, green, blue] = incandescence(GLOW.0).to_array();
    let glow = PointLight {
        color: Color::linear_rgb(red, green, blue),
        intensity: 0.0,
        range: 30.0,
        radius: 0.1,
        shadow_maps_enabled: false,
        ..default()
    };
    commands.spawn((
        Spot,
        glow,
        Visibility::Hidden,
        DespawnOnExit(Screen::Gameplay),
    ));
}

/// Run condition: the line and the glow of the laser are not spawned yet.
pub fn unspawned(pilots: Query<(), With<Pilot>>) -> bool {
    pilots.is_empty()
}

/// The line of the pilot beam, with its look.
type Lines<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        &'static MeshMaterial3d<StandardMaterial>,
    ),
    (With<Pilot>, Without<Spot>),
>;

/// The glow at the spot.
type Glows<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut PointLight,
    ),
    (With<Spot>, Without<Pilot>),
>;

/// Lays the line of the pilot beam along the beam, as clear as the air scatters it, and lights the
/// glow at the spot with the power the rock gives off there as light; hides both while the laser
/// rests.
pub fn show(
    laser: Res<Laser>,
    (skies, telemetry): (Res<Skies>, Res<ShipTelemetry>),
    mut lines: Lines,
    mut glows: Glows,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let beam = laser.lens.beam;
    let air = haze(&skies, &telemetry);
    for (mut at, mut shown, look) in &mut lines {
        let Some(beam) = beam.filter(|_| air > 0.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let way = beam.to - beam.from;
        *at = Transform::from_translation(beam.from + way * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)))
            .with_scale(Vec3::new(1.0, way.length(), 1.0));
        shown.set_if_neq(Visibility::Visible);
        let clear = materials.get(&look.0).map_or(0.0, |m| m.base_color.alpha());
        if (clear - air).abs() > STEP
            && let Some(mut material) = materials.get_mut(&look.0)
        {
            material.base_color.set_alpha(air);
        }
    }
    let lumens = laser.lens.working * GLOW.1 * GLOW.2;
    for (mut at, mut shown, mut light) in &mut glows {
        let Some(beam) = beam.filter(|_| lumens > 0.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        at.translation = beam.to + (beam.from - beam.to).normalize_or_zero() * 0.2;
        light.intensity = lumens;
        shown.set_if_neq(Visibility::Visible);
    }
}
