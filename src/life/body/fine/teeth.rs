//! Teeth: small hooked cones of ivory, set in rows along a jaw, behind the lips: the teeth of the
//! skull stand inside the lower jaw while the mouth is closed and those of the jaw inside the skull,
//! so they show only when it opens.

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use super::skull::Skull;
use super::tune::{TEETH, TOOTH_IN, TOOTH_LONG, TOOTH_ROOT, TOOTH_THICK};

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
            skin.mark(first, |_, _| true);
        }
    }
}

/// Adds a row of teeth on each side of `skull` to `skin`, in the frame of the head: those of the
/// lower jaw when `lower`, pointing up into the skull, or those of the skull, pointing down into the
/// jaw. Five on each side, one a long fang, hooked towards the throat, each rooted behind the mouth
/// line so its open root never shows.
pub fn rows(skull: &Skull, look: &Look, skin: &mut Skin, lower: bool) {
    let (face, half) = (skull.face, skull.half);
    let (way, fang) = if lower { (1.0, 2) } else { (-1.0, 1) };
    let row = Row {
        axis: Vec3::Y * way,
        hook: Vec3::Z,
        thick: TOOTH_THICK * face.tip[0] * half.x,
        tile: look.tile,
    };
    let spots = [-1.0, 1.0].into_iter().flat_map(|side: f32| {
        (0..5).map(move |i| {
            let t = TEETH.0 + TEETH.1 * face.muzzle * i as f32;
            let (lips, jaw) = (face.lips(t), face.lips(t) - face.chin(t));
            let room = if lower { face.crown(t) - lips } else { jaw };
            let root = Vec3::new(
                side * TOOTH_IN * face.wide(t) * half.x,
                (lips - way * TOOTH_ROOT * jaw) * half.y,
                (2.0 * t - 1.0) * half.z,
            );
            let long = if i == fang {
                TOOTH_LONG.0
            } else {
                TOOTH_LONG.1
            };
            (root, long * room * half.y)
        })
    });
    row.set(skin, spots);
}
