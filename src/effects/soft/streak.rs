//! The geometry of a spark or a drop: a thin quad stretched along its flight, from where it is back to
//! where it was [`STRETCH`] seconds ago, turned about its flight to face the eye. The round falloff of
//! the shader makes it a soft streak with rounded ends, never a hard rectangle; its head, the leading
//! edge, is the brightest and its tail fades to [`TAIL`], as stretched billboards do in real-time
//! effects
//! (<https://docs.unity.com/en-us/engine/current/script-reference/unityengine/particlesystemrenderer/lengthscale>,
//! <https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips>).

use bevy::prelude::*;

use super::Look;
use super::heat::tint;
use super::pool::Sprite;
use super::quad::{Corner, Quad, View, least, strength};
use super::tune::{HOT, NEAR, STREAK_MAX, STRETCH, TAIL};
use crate::render::smoothstep;

/// Returns the unit way along the picture of a flight of `velocity` seen along `look`, the unit way
/// from the thing to the eye: up the picture when it flies straight at the eye or not at all.
fn across_view(velocity: Vec3, look: Vec3, view: &View) -> Vec3 {
    (velocity - look * velocity.dot(look)).normalize_or(view.up)
}

/// The span of a streak: its head, its tail, half its width across, the unit way to the eye and the
/// metres to it.
type Span = (Vec3, Vec3, Vec3, Vec3, f32);

/// Returns the span of `sprite` seen from `view`: its head a radius ahead of it, its tail where it was
/// [`STRETCH`] seconds ago (no more than [`STREAK_MAX`] metres back) and a radius further, as wide as
/// twice its radius and never under [`least`] rows.
fn span(sprite: &Sprite, view: &View) -> Span {
    let to_eye = view.eye - sprite.at;
    let distance = to_eye.length().max(1e-3);
    let look = to_eye / distance;
    let width = sprite.radius.max(0.5 * least(distance));
    let back = (-sprite.velocity * STRETCH).clamp_length_max(STREAK_MAX);
    let way = across_view(sprite.velocity, look, view);
    let side = way.cross(look).normalize_or(view.right) * width;
    (
        sprite.at + way * width,
        sprite.at + back - way * width,
        side,
        look,
        distance,
    )
}

/// Returns the quad of spark or drop `sprite` seen from `view`, along its [`span`]: opaque at its head,
/// thinned to [`TAIL`] at its tail. A spark carries the code that makes it glow, a drop its wetness.
pub fn streak(sprite: &Sprite, view: &View) -> Quad {
    let (head, tail, side, look, distance) = span(sprite, view);
    let alpha = sprite.alpha * strength(sprite.share()) * smoothstep(NEAR.0, NEAR.1, distance);
    let tone = Vec3::from_array(tint(sprite));
    let (lead, fade) = (
        tone.extend(alpha).to_array(),
        tone.extend(alpha * TAIL).to_array(),
    );
    let code = match sprite.look {
        Look::Drop(wet) => [0.0, -wet],
        _ => [0.0, HOT],
    };
    let up = sprite.ground.1;
    let normal = (up + look).normalize_or(up);
    let corner = |at: Vec3, colour: [f32; 4], uv: [f32; 2]| Corner {
        at,
        normal,
        colour,
        uv,
        fade: code,
    };
    [
        corner(tail - side, fade, [-1.0, -1.0]),
        corner(tail + side, fade, [1.0, -1.0]),
        corner(head + side, lead, [1.0, 1.0]),
        corner(head - side, lead, [-1.0, 1.0]),
    ]
}
