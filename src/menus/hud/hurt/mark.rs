//! One arc at the edge of the screen: a blow, where it came from and how long ago it landed.

use bevy::prelude::*;

use super::tune::{GUARDED, HOLD, LIFE, PEAK};
use crate::combat::Weight;
use crate::ui::theme;

/// One arc at the edge of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// Where the blow came from, in radians from the way the camera looked: 0 ahead, positive to
    /// the right.
    pub bearing: f32,
    /// How hard it landed.
    pub weight: Weight,
    /// Whether a guard blocked or parried it.
    pub guarded: bool,
    /// Seconds since it landed.
    pub age: f32,
}

impl Mark {
    /// Returns the opacity of the arc at its centre, before the setting scales it: by the weight
    /// of the blow, dimmer for a guarded one, whole for [`HOLD`] seconds and then fading out by
    /// [`LIFE`].
    pub fn alpha(&self) -> f32 {
        let fade = ((self.age - HOLD) / (LIFE - HOLD)).clamp(0.0, 1.0);
        let guard = [1.0, GUARDED][usize::from(self.guarded)];
        PEAK[self.weight as usize] * guard * (1.0 - fade) * (1.0 - fade)
    }

    /// Returns the colour of the arc: white for a guarded blow, the danger red for harm taken.
    pub fn colour(&self) -> Color {
        [theme::DANGER, theme::TEXT][usize::from(self.guarded)]
    }
}

/// Returns the shortest turn between two bearings, in radians from 0 to a half turn.
pub fn apart(a: f32, b: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let gap = (a - b).rem_euclid(turn);
    gap.min(turn - gap)
}
