//! The camera shake and the punch of the field of view: trauma that blows and quakes add and time
//! takes away, turned into a small turn of the camera along smooth noise, and a brief narrowing of
//! the view on a heavy blow. Pure: the systems of [`super::feel`] feed it and lay it on the camera.

use bevy::prelude::*;

use super::tune::{MAX_TURN, PUNCH_SECONDS, SHAKE_HZ};
use crate::render::CameraShake;

/// The shake of the camera under way.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Shake {
    /// Trauma left, 0 to 1.
    pub trauma: f32,
    /// Trauma lost per second.
    pub decay: f32,
    /// Narrowing of the field of view at the start of the punch under way, in radians.
    pub punch: f32,
    /// Seconds left of that punch.
    pub punch_left: f32,
    /// Seconds the shake has run, which the noise follows.
    pub time: f32,
    /// What was laid on the camera last: the rotation and the field of view written, and the turn
    /// and the narrowing they held.
    pub lens: Option<(Quat, f32, Quat, f32)>,
}

/// Returns smooth noise between -1 and 1 at `t` seconds for the channel `seed`.
fn noise(t: f32, seed: f32) -> f32 {
    let a = (t * SHAKE_HZ + seed).sin();
    let b = (t * SHAKE_HZ * 1.618 + 2.3 * seed).sin();
    0.5 * (a + b)
}

impl Shake {
    /// Adds `shake` to the trauma, at most 1, and makes it last until the later of its own end and
    /// the end of the shake under way.
    pub fn add(&mut self, shake: CameraShake) {
        let left = self.trauma / self.decay.max(f32::EPSILON);
        let end = left.max(shake.seconds.max(0.05));
        self.trauma = (self.trauma + shake.amount.max(0.0)).min(1.0);
        self.decay = self.trauma / end;
    }

    /// Starts a punch of the field of view narrowing it by `radians`, unless a stronger one is under
    /// way.
    pub fn punch(&mut self, radians: f32) {
        let now = self.punch * self.punch_left / PUNCH_SECONDS;
        if radians > now {
            (self.punch, self.punch_left) = (radians, PUNCH_SECONDS);
        }
    }

    /// Runs the shake `dt` seconds on.
    pub fn step(&mut self, dt: f32) {
        self.trauma = (self.trauma - self.decay * dt).max(0.0);
        self.punch_left = (self.punch_left - dt).max(0.0);
        self.time += dt;
        if self.trauma <= 0.0 && self.punch_left <= 0.0 {
            self.time = 0.0;
        }
    }

    /// Returns the turn of the camera now, scaled by `factor` of the setting: trauma squared times
    /// the most turn, along the noise.
    pub fn turn(&self, factor: f32) -> Quat {
        let s = self.trauma * self.trauma * factor;
        let [yaw, pitch, roll] = [0.0, 100.0, 200.0].map(|seed| noise(self.time, seed));
        Quat::from_euler(
            EulerRot::YXZ,
            MAX_TURN[0] * s * yaw,
            MAX_TURN[1] * s * pitch,
            MAX_TURN[2] * s * roll,
        )
    }

    /// Returns how much the field of view widens now, scaled by `factor` of the setting: negative
    /// while a punch narrows it, eased back to nothing.
    pub fn widen(&self, factor: f32) -> f32 {
        let k = (self.punch_left / PUNCH_SECONDS).clamp(0.0, 1.0);
        -self.punch * k * k * factor
    }

    /// Returns true while there is a shake or a punch to lay, or one to take off the camera.
    pub fn active(&self) -> bool {
        self.trauma > 0.0 || self.punch_left > 0.0 || self.lens.is_some()
    }

    /// Returns the rotation and the field of view of the camera as the rig left them: what it holds
    /// less what was laid on it last, unless something wrote it since.
    pub fn base(&self, rotation: Quat, fov: f32) -> (Quat, f32) {
        let Some((written, wide, turn, widen)) = self.lens else {
            return (rotation, fov);
        };
        let rotation = match rotation == written {
            true => rotation * turn.inverse(),
            false => rotation,
        };
        let fov = if fov == wide { fov - widen } else { fov };
        (rotation, fov)
    }
}
