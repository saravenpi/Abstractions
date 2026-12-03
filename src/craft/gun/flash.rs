//! The muzzle of a shot: a warm light and a glowing cone of flame out of the muzzle, lit for
//! [`FLASH_FRAMES`] frames whatever the frame rate and fading over them, the gunsmoke it leaves, and
//! the small kick the shot gives the camera.

use bevy::prelude::*;

use super::MuzzleFlash;
use super::tune::{FLAME, FLASH_FRAMES, FLASH_LIGHT, KICK_SECONDS, KICK_TRAUMA};
use crate::condition::luck;
use crate::effects::{Look, Puff};
use crate::render::CameraShake;
use crate::screens::Screen;

/// Metres behind the muzzle the plane that soft smoke fades into lies, so smoke never meets it.
const SMOKE_BEHIND: f32 = 100.0;

/// The mesh and the material of the flame of a flash, made once.
#[derive(Resource, Debug, Clone)]
pub struct FlashLook {
    /// A cone a metre long, tip up, its middle at the origin.
    cone: Handle<Mesh>,
    /// Unlit, additive and bright past 1, so it blooms.
    flame: Handle<StandardMaterial>,
}

/// Builds the look of the flashes once.
pub fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let flame = StandardMaterial {
        base_color: Color::linear_rgba(7.0, 3.6, 1.1, 0.9),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    commands.insert_resource(FlashLook {
        cone: meshes.add(Cone::new(0.5, 1.0)),
        flame: materials.add(flame),
    });
}

/// Returns how bright a flash is in its frame `frames` after the shot, 1 in the first: it fades
/// over [`FLASH_FRAMES`] frames and is out after them.
pub fn glow(frames: u32) -> Option<f32> {
    (frames < FLASH_FRAMES).then(|| 1.0 - 0.7 * frames as f32 / FLASH_FRAMES as f32)
}

/// Spawns the flash of a shot at the muzzle `origin` along `way`, its flame `size` times its usual
/// length and width when the look is built.
pub fn flash(
    commands: &mut Commands,
    look: Option<&FlashLook>,
    (origin, way): (Vec3, Vec3),
    size: f32,
) {
    let light = PointLight {
        intensity: FLASH_LIGHT,
        range: 10.0,
        radius: 0.12,
        color: Color::srgb(1.0, 0.72, 0.35),
        shadow_maps_enabled: false,
        ..default()
    };
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Z));
    let at = Transform::from_translation(origin).with_rotation(turn);
    let flash = MuzzleFlash { frames: 0 };
    let mut spawned = commands.spawn((flash, light, at, DespawnOnExit(Screen::Gameplay)));
    if let Some(look) = look {
        let (width, length) = (FLAME.0 * size, FLAME.1 * size);
        let place =
            Transform::from_xyz(0.0, 0.5 * length, 0.0).with_scale(Vec3::new(width, length, width));
        spawned.with_child((
            Mesh3d(look.cone.clone()),
            MeshMaterial3d(look.flame.clone()),
            place,
        ));
    }
}

/// Fades every flash by the frame, shrinking its flame with its light, and lets go of it once its
/// frames are over.
pub fn fade(
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut MuzzleFlash, &mut PointLight, &mut Transform)>,
) {
    for (entity, mut flash, mut light, mut place) in &mut flashes {
        let Some(bright) = glow(flash.frames) else {
            commands.entity(entity).despawn();
            continue;
        };
        light.intensity = FLASH_LIGHT * bright;
        place.scale = Vec3::splat(bright);
        flash.frames += 1;
    }
}

/// Sends the muzzle smoke of a shot from `origin` along `dir`: a few soft grey puffs that drift
/// slowly on, swell and thin out within about a second, shorter than real smoke so it never hides
/// the aim.
pub fn smoke(puffs: &mut MessageWriter<Puff>, origin: Vec3, dir: Vec3, seed: u32) {
    let (u, v) = dir.any_orthonormal_pair();
    let ground = (origin - dir * SMOKE_BEHIND, dir);
    for k in 0..3u32 {
        let rx = luck(seed ^ k.wrapping_mul(0x9e37) ^ 0x51) * 2.0 - 1.0;
        let ry = luck(seed ^ k.wrapping_mul(0x9e37) ^ 0xa3) * 2.0 - 1.0;
        let drift = (dir + (u * rx + v * ry) * 0.35).normalize_or(dir);
        puffs.write(Puff {
            at: origin + dir * (0.05 + 0.08 * k as f32),
            velocity: drift * (0.5 + 0.4 * luck(seed ^ k ^ 0x3c)),
            radius: 0.04 + 0.015 * k as f32,
            grow: 0.35,
            life: 0.9 + 0.3 * luck(seed ^ k ^ 0x77),
            colour: [0.32, 0.32, 0.33],
            alpha: 0.35,
            ground,
            look: Look::Gas,
        });
    }
}

/// Returns the small kick a shot of a gun of `kick` gives the camera: a short shake, more for a
/// harder gun.
pub fn camera_kick(kick: f32) -> CameraShake {
    CameraShake {
        amount: (KICK_TRAUMA * kick).clamp(0.0, 0.5),
        seconds: KICK_SECONDS,
    }
}
