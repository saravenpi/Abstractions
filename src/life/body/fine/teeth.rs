//! Teeth: small hooked cones of ivory, set in rows along a jaw.

use bevy::math::{Vec2, Vec3};

use super::pipe::{Bow, pipe};
use super::sheet::Skin;

/// Linear RGB colour of a tooth.
const IVORY: [f32; 3] = [0.86, 0.8, 0.66];

/// Curl of a tooth from root to tip, in radians.
const HOOK: f32 = 0.5;

/// A row of teeth that all point one way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    /// Unit direction the teeth point.
    pub axis: Vec3,
    /// Unit direction their tips hook towards, square to the axis.
    pub hook: Vec3,
    /// Radius of a tooth at its root, in metres.
    pub thick: f32,
    /// Metres of one repeat of the hide detail.
    pub tile: f32,
}

impl Row {
    /// Adds to `skin` one tooth at each root of `teeth`, as long as the length given with it.
    pub fn set(&self, skin: &mut Skin, teeth: impl Iterator<Item = (Vec3, f32)>) {
        for (from, length) in teeth {
            let bow = Bow {
                from,
                axis: self.axis,
                bend: self.hook,
                length,
                curl: HOOK,
            };
            let wide = |u: f32| Vec2::splat(self.thick * (1.0 - u).max(0.0).powf(0.7));
            let first = skin.tube(&pipe(&bow.path(4), self.hook, 6, wide), self.tile);
            skin.paint(first, |_, _| IVORY);
        }
    }
}
