//! The look of each part of a comet at a time: the curves of its tails and jets, and the glow of
//! each part, which follows its activity and the light it gets from the star.

use bevy::prelude::*;

use super::comets::Part;
use super::glow::CometUniform;
use super::jets::jets;
use super::tails::{Knot, dust, ions};
use super::tune::{COMA_CAP, JET_GLOW, TAIL_CAP, TAIL_GLOW};
use crate::universe::{AU, Comet};

/// Linear colour of the ion tail: the blue glow of CO+ ions near 427 nm.
const ION_BLUE: Vec3 = Vec3::new(0.25, 0.45, 1.0);

/// Warm tint applied to sunlight scattered by comet dust grains.
const DUST_TINT: Vec3 = Vec3::new(1.0, 0.94, 0.82);

/// Returns how bright the light a comet scatters is at `time`, on the scale of [`TAIL_GLOW`]:
/// its activity times the starlight at its distance, both 1 at 1 AU of light.
fn brightness(comet: &Comet, time: f64) -> f32 {
    let activity = comet.activity(time);
    if activity <= 0.0 {
        return 0.0;
    }
    let r = comet.orbit.position(time).length();
    let light = (AU * comet.luminosity.sqrt() / r).powi(2);
    TAIL_GLOW * ((activity * light) as f32).powf(0.35).min(2.5)
}

/// Returns the knot tracks of `part` of `comet` at `time`, none for a part drawn as a ball, and
/// the glow of its material, lit by the colour `star` of its star.
pub(super) fn look(
    part: Part,
    comet: &Comet,
    time: f64,
    star: Vec3,
) -> (Option<Vec<Vec<Knot>>>, CometUniform) {
    let level = brightness(comet, time);
    match part {
        Part::Nucleus | Part::Coma => (None, CometUniform::coma(star, level.min(COMA_CAP))),
        Part::Ions => (
            Some(vec![ions(comet, time)]),
            CometUniform::tail(ION_BLUE, level.min(TAIL_CAP)),
        ),
        Part::Dust => (
            Some(vec![dust(comet, time)]),
            CometUniform::tail(star * DUST_TINT, 0.65 * level.min(TAIL_CAP)),
        ),
        Part::Jets => (
            Some(jets(comet, time)),
            CometUniform::tail(star * DUST_TINT, JET_GLOW * level.min(TAIL_CAP)),
        ),
    }
}
