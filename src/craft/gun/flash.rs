//! The muzzle of a shot: a warm light lit for [`FLASH_FRAMES`] frames whatever the frame rate and
//! fading over them, a flame of hot gas and the gunsmoke it leaves, both soft sprites of
//! `crate::effects`, and the small kick the shot gives the camera.

use bevy::prelude::*;

use super::MuzzleFlash;
use super::tune::{FLAME, FLASH_FRAMES, FLASH_LIGHT, KICK_SECONDS, KICK_TRAUMA};
use crate::condition::luck;
use crate::effects::{Look, Puff};
use crate::render::CameraShake;
use crate::screens::Screen;

/// Metres behind the muzzle the plane that soft smoke fades into lies, so smoke never meets it.
const SMOKE_BEHIND: f32 = 100.0;

/// Returns how bright a flash is in its frame `frames` after the shot, 1 in the first: it fades
/// over [`FLASH_FRAMES`] frames and is out after them.
pub fn glow(frames: u32) -> Option<f32> {
    (frames < FLASH_FRAMES).then(|| 1.0 - 0.7 * frames as f32 / FLASH_FRAMES as f32)
}

/// Spawns the light of the flash of a shot at the muzzle `origin`.
pub fn flash(commands: &mut Commands, origin: Vec3) {
    glare(commands, origin, 1.0);
}

/// Spawns a flash at `origin`, `size` times as bright and as far-reaching as that of a shot: 1 for
/// a muzzle, more for a burst.
pub fn glare(commands: &mut Commands, origin: Vec3, size: f32) {
    let light = PointLight {
        intensity: FLASH_LIGHT * size,
        range: 10.0 * size.sqrt(),
        radius: 0.12,
        color: Color::srgb(1.0, 0.72, 0.35),
        shadow_maps_enabled: false,
        ..default()
    };
    let at = Transform::from_translation(origin);
    let flash = MuzzleFlash {
        frames: 0,
        peak: FLASH_LIGHT * size,
    };
    commands.spawn((flash, light, at, DespawnOnExit(Screen::Gameplay)));
}

/// Sends the flame of a shot from the muzzle `origin` along `way`, `size` times its usual length and
/// width, rolled by `seed`: three puffs of hot gas along the way out, the widest at the muzzle,
/// swelling and cooling from white-yellow to red within a few frames, soft and glowing, never a hard
/// cone.
pub fn flame(puffs: &mut MessageWriter<Puff>, (origin, way): (Vec3, Vec3), size: f32, seed: u32) {
    let dir = way.normalize_or(Vec3::NEG_Z);
    let ground = (origin - dir * SMOKE_BEHIND, dir);
    for k in 0..3u32 {
        let along = (k as f32 + 0.5) / 3.0 * FLAME.1 * size * 1.2;
        let radius = FLAME.0 * size * (1.2 - 0.3 * k as f32);
        puffs.write(Puff {
            at: origin + dir * along,
            velocity: dir * (3.0 + 2.0 * k as f32 + luck(seed ^ k ^ 0x2b)),
            radius,
            grow: 4.0 * radius,
            life: 0.06 + 0.015 * k as f32,
            colour: [1.0, 0.88, 0.6],
            alpha: 1.0,
            ground,
            look: Look::Hot,
        });
    }
}

/// Fades the light of every flash by the frame, and lets go of it once its frames are over.
pub fn fade(
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut MuzzleFlash, &mut PointLight)>,
) {
    for (entity, mut flash, mut light) in &mut flashes {
        let Some(bright) = glow(flash.frames) else {
            commands.entity(entity).despawn();
            continue;
        };
        light.intensity = flash.peak * bright;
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
