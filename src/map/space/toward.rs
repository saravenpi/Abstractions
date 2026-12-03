//! The camera of the 3D view and the pointer: the point under the pointer, the zoom that keeps
//! a point where it is drawn, where the camera stands, the fade of a level the zoom carries out,
//! and where north is.

use bevy::prelude::*;

use super::eye::Eye;
use super::tune::{FADE_FROM, FOV};
use crate::computer::SIZE;
use crate::space::UniPos;

impl Eye {
    /// Returns the camera brought closer by `notches` around `toward`: the focus moves toward
    /// it by the share the distance shrinks, so `toward` stays where it is drawn, as the place
    /// under the pointer does on a flat map.
    pub fn zoomed_at(self, notches: f32, toward: UniPos) -> Eye {
        let closer = self.zoomed(notches);
        if self.dist <= 0.0 {
            return closer;
        }
        let kept = closer.dist / self.dist;
        Eye {
            focus: toward + (self.focus - toward) * kept,
            ..closer
        }
    }

    /// Returns the point drawn at `at`, in map units from the top left corner of the map, on
    /// the plane through the focus that faces the camera.
    pub fn pointed(&self, at: Vec2) -> UniPos {
        let [right, up, _] = self.basis();
        let point = Vec2::new(at.x, -at.y) / SIZE * 2.0 - Vec2::new(1.0, -1.0);
        let reach = self.dist * f64::from(FOV * 0.5).tan();
        self.focus + (right * f64::from(point.x) + up * f64::from(point.y)) * reach
    }

    /// Returns how much of the rows of a level left past `leave` metres shows, from 1 while the
    /// camera is within [`FADE_FROM`] of the way out to 0 at the edge, so a level fades out as
    /// the zoom carries the camera out of it instead of vanishing at once.
    pub fn fade(&self, leave: Option<f64>) -> f32 {
        let Some(leave) = leave.filter(|leave| *leave > 0.0) else {
            return 1.0;
        };
        ((leave - self.dist) / (leave * (1.0 - FADE_FROM))).clamp(0.0, 1.0) as f32
    }

    /// Returns where the camera stands: back from its focus along the way it looks.
    pub fn camera(&self) -> UniPos {
        let [.., ahead] = self.basis();
        self.focus - ahead * self.dist
    }

    /// Returns the clockwise turn from up, in radians, of north on the picture: the way -Z,
    /// the north of the charts, is drawn from where the camera stands.
    pub fn north(&self) -> f32 {
        let (sin, cos) = self.yaw.sin_cos();
        sin.atan2(cos * self.pitch.sin())
    }
}

#[cfg(test)]
#[path = "toward_tests.rs"]
mod tests;
