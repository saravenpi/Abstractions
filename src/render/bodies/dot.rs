//! The dot a far planet or moon is drawn as: a body too small to cover a pixel is grown to one,
//! so the light it sends stays a steady point in the sky.
//!
//! The dot stands for light. A body between the camera and the star turns its night side to
//! the camera and sends none, so it gets no dot: grown to a pixel it was an opaque black disc
//! three quarters as wide as the star, drawn over its centre for as long as the body crossed it.
//! Such a body is drawn at its true size, which is what covers the star in an eclipse.

use bevy::math::DVec3;

use crate::render::celestial::smoothstep;
use crate::render::moons::phase;

/// Smallest angular radius in radians a lit planet is drawn with: about a pixel, a steady dot.
pub const PLANET_ANGLE: f32 = 0.0035;

/// Lit shares of the disc of a body between which its dot grows from nothing to
/// [`PLANET_ANGLE`]: none for a thin crescent, all of it from the half disc on. Shares of 1.
pub const DOT_PHASE: (f32, f32) = (0.1, 0.5);

/// Returns the smallest angular radius in radians a body `pos` metres from the star is drawn
/// with for a camera at `eye`, when what it draws is `grow` times the radius of the body: the
/// dot of [`PLANET_ANGLE`] by the lit share the body shows, and nothing for one that shows its
/// night side.
pub fn least(grow: f32, pos: DVec3, eye: DVec3) -> f32 {
    PLANET_ANGLE * grow * smoothstep(DOT_PHASE.0, DOT_PHASE.1, phase(pos, eye))
}
