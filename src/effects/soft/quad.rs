//! The geometry of the soft sprites: a puff is a quad that faces the eye, pushed toward it by its radius
//! so it does not cut into what it touches; a mark is a quad laid on its surface; a spark or a drop is a
//! quad stretched along its flight ([`super::streak`]); a trail is a ribbon of quads that faces the eye
//! ([`super::ribbon`]). Every corner carries the place in the quad the shader
//! rounds the sprite by, and the height over its ground it fades by. [`faded`] is the opacity the shader gives a point.

use bevy::prelude::*;

use super::Look;
use super::heat::tint;
use super::pool::Sprite;
#[cfg(test)]
use super::tune::EDGE;
use super::tune::{DOME, FADE_IN, HOT, LAY_LIFT, NEAR};
use crate::effects::combat::{LEAST_ROWS, ROW};
use crate::render::smoothstep;

/// The eye as the sprites see it, in the frame of the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Where the eye is.
    pub eye: Vec3,
    /// The right of the picture.
    pub right: Vec3,
    /// The up of the picture.
    pub up: Vec3,
}

/// One corner of a quad.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Corner {
    /// Where it is.
    pub at: Vec3,
    /// The normal it is lit by.
    pub normal: Vec3,
    /// Linear colour and opacity.
    pub colour: [f32; 4],
    /// Its place in the sprite, -1 to 1 across and up: the rim is at a length of 1.
    pub uv: [f32; 2],
    /// Its height over the ground in metres, and the metres over which the sprite fades in from the
    /// ground; for a mark or a trail, 0 and minus its wetness.
    pub fade: [f32; 2],
}

/// A quad: four corners wound anticlockwise seen from the eye.
pub type Quad = [Corner; 4];

/// The places of the four corners in a sprite.
const CORNERS: [Vec2; 4] = [
    Vec2::new(-1.0, -1.0),
    Vec2::new(1.0, -1.0),
    Vec2::new(1.0, 1.0),
    Vec2::new(-1.0, 1.0),
];

/// Returns the opacity of a sprite at place `uv` in it, as the shader gives it: 1 at the middle, falling
/// smoothly to 0 at the rim and nothing past it.
#[cfg(test)]
pub fn radial(uv: Vec2) -> f32 {
    (1.0 - uv.length_squared()).max(0.0).powf(EDGE)
}

/// Returns the opacity of a puff at place `uv`, `height` metres over its ground, which it fades in from
/// over `fade` metres: none where it meets the ground, none under it.
#[cfg(test)]
pub fn faded(uv: Vec2, height: f32, fade: f32) -> f32 {
    radial(uv) * smoothstep(0.0, fade.max(1e-4), height)
}

/// Returns the strength of a sprite at `share` of its life: in fast, then out slowly to nothing.
pub fn strength(share: f32) -> f32 {
    smoothstep(0.0, FADE_IN, share) * (1.0 - share).max(0.0).powf(1.5)
}

/// Returns the least radius in metres of a sprite `distance` metres from the eye: half of
/// [`LEAST_ROWS`] rows, so it spans them.
pub fn least(distance: f32) -> f32 {
    0.5 * LEAST_ROWS * ROW * distance
}

/// Returns the quad of puff `sprite` seen from `view`: facing the eye, at least [`least`] across,
/// pushed toward the eye by its radius and shrunk so it keeps its size in the picture, faded near the
/// eye. Each corner keeps the height over the ground of the quad before the push; a hot puff instead
/// carries the code that makes it glow, and fades in before what is behind it over its radius.
pub fn billboard(sprite: &Sprite, view: &View) -> Quad {
    let to_eye = view.eye - sprite.at;
    let distance = to_eye.length().max(1e-3);
    let radius = sprite.radius.max(least(distance));
    let push = radius.min(0.5 * distance);
    let keep = (distance - push) / distance;
    let centre = sprite.at + to_eye / distance * push;
    let alpha = sprite.alpha * strength(sprite.share()) * smoothstep(NEAR.0, NEAR.1, distance);
    let colour = Vec3::from_array(tint(sprite)).extend(alpha).to_array();
    let (point, up) = sprite.ground;
    let hot = sprite.look == Look::Hot;
    CORNERS.map(|uv| {
        let out = view.right * uv.x + view.up * uv.y;
        let height = (sprite.at + out * radius - point).dot(up);
        Corner {
            at: centre + out * radius * keep,
            normal: (up * DOME + out).normalize_or(up),
            colour,
            uv: uv.to_array(),
            fade: if hot {
                [0.0, HOT - radius]
            } else {
                [height, radius]
            },
        }
    })
}

/// Returns the quad of mark `sprite`, of wetness `wet`, laid flat on its ground a hair over it.
pub fn laid(sprite: &Sprite, wet: f32) -> Quad {
    let (_, up) = sprite.ground;
    let (u, v) = up.any_orthonormal_pair();
    let centre = sprite.at + up * LAY_LIFT;
    let alpha = sprite.alpha * strength(sprite.share());
    let colour = Vec3::from_array(sprite.colour).extend(alpha).to_array();
    CORNERS.map(|uv| Corner {
        at: centre + (u * uv.x + v * uv.y) * sprite.radius,
        normal: up,
        colour,
        uv: uv.to_array(),
        fade: [0.0, -wet],
    })
}
