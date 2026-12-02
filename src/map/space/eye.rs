//! The camera of the 3D view of space, as plain numbers: where it looks, from which side and
//! from how far. It turns around its focus, and everything is placed by its distance to the
//! focus as a share of the distance of the camera, so one view holds a moon and a galaxy.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;

use super::tune::{DEEP, EASE, FARTHEST, FOV, NEAR, NEAREST, PITCH, PITCH_MIN, THERE, TURN, YAW};
use crate::computer::{SIZE, ZOOM_STEP};
use crate::space::UniPos;

/// Where the camera of the map looks and from where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eye {
    /// The point looked at, which the camera turns around.
    pub focus: UniPos,
    /// Turn of the camera around the axis of the orbits, in radians. At 0 north is away.
    pub yaw: f32,
    /// Height of the camera over the plane of the orbits, in radians, up to a quarter turn.
    pub pitch: f32,
    /// Metres from the camera to the focus, or 0 before the view was framed.
    pub dist: f64,
}

impl Default for Eye {
    /// Returns the camera as the view opens, not framed yet.
    fn default() -> Self {
        Self {
            focus: UniPos::default(),
            yaw: YAW,
            pitch: PITCH,
            dist: 0.0,
        }
    }
}

impl Eye {
    /// Returns the axes of the camera: to its right, up and ahead.
    pub fn basis(&self) -> [DVec3; 3] {
        let (sy, cy) = f64::from(self.yaw).sin_cos();
        let (sp, cp) = f64::from(self.pitch).sin_cos();
        [
            DVec3::new(cy, 0.0, -sy),
            DVec3::new(-sy * sp, cp, -cy * sp),
            DVec3::new(-cp * sy, -sp, -cp * cy),
        ]
    }

    /// Returns the metres one map unit stands for at the focus.
    pub fn metres(&self) -> f64 {
        self.dist * f64::from(FOV * 0.5).tan() / f64::from(0.5 * SIZE)
    }

    /// Returns where `at` is drawn, as a chart point from -1 to 1 across the map with up
    /// positive, and the map units one metre takes there. Nothing behind the camera or before
    /// the view was framed.
    pub fn project(&self, at: UniPos) -> Option<(Vec2, f64)> {
        if self.dist <= 0.0 {
            return None;
        }
        let [right, up, ahead] = self.basis();
        let offset = (at - self.focus) / self.dist;
        let depth = offset.dot(ahead) + 1.0;
        if depth < NEAR {
            return None;
        }
        let scale = 1.0 / (depth * f64::from(FOV * 0.5).tan());
        let point = DVec2::new(offset.dot(right), offset.dot(up)) * scale;
        Some((point.as_vec2(), f64::from(0.5 * SIZE) * scale / self.dist))
    }

    /// Returns the camera turned by a drag of `drag` map units: sideways around the axis of
    /// the orbits, up and down between edge on and straight above.
    pub fn turned(self, drag: Vec2) -> Eye {
        Eye {
            yaw: self.yaw - drag.x * TURN,
            pitch: (self.pitch + drag.y * TURN).clamp(PITCH_MIN, FRAC_PI_2),
            ..self
        }
    }

    /// Returns the camera brought closer by `notches` of the wheel, within its limits.
    pub fn zoomed(self, notches: f32) -> Eye {
        let closer = f64::from(ZOOM_STEP.powf(notches * DEEP));
        Eye {
            dist: (self.dist / closer).clamp(NEAREST, FARTHEST),
            ..self
        }
    }

    /// Returns the camera with the picture moved by `by` map units, the focus sliding in the
    /// plane of the orbits.
    pub fn panned(self, by: Vec2) -> Eye {
        let [right, ..] = self.basis();
        let ahead = DVec3::new(right.z, 0.0, -right.x);
        let slide = ahead * f64::from(by.y) - right * f64::from(by.x);
        Eye {
            focus: self.focus + slide * self.metres(),
            ..self
        }
    }

    /// Returns the camera `dt` seconds closer to `goal`, and `goal` itself once it is there or
    /// before the view was framed. The distance eases by its ratio, so a zoom feels even.
    pub fn eased(self, goal: Eye, dt: f32) -> Eye {
        let gap = goal.focus - self.focus;
        let ratio = (goal.dist / self.dist.max(f64::MIN_POSITIVE)).ln();
        let turn = (goal.yaw - self.yaw).abs() + (goal.pitch - self.pitch).abs();
        let there = gap.length() < THERE * self.dist && ratio.abs() < THERE;
        if self.dist <= 0.0 || (there && f64::from(turn) < THERE) {
            return goal;
        }
        let share = 1.0 - (-EASE * dt).exp();
        Eye {
            focus: self.focus + gap * f64::from(share),
            yaw: self.yaw + (goal.yaw - self.yaw) * share,
            pitch: self.pitch + (goal.pitch - self.pitch) * share,
            dist: self.dist * (ratio * f64::from(share)).exp(),
        }
    }
}

#[cfg(test)]
#[path = "eye_tests.rs"]
mod tests;
