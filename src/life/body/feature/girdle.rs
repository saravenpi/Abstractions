//! The shoulders and the haunches of a skeletal body, and the flight muscles of a flyer.
//!
//! Cuyer 1905, "Anatomy for artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>): the
//! scapula of a quadruped lies flat on the side of the chest, and the upper arm and the thigh lie in
//! the muscle of the trunk. A shoulder or a haunch is therefore a flat slab laid against the side of
//! the trunk as the hide draws it (`girth`): it reaches from under the hip, over the root of the leg,
//! up to just under the back line, and stands out of the side by a little. Before, it was a ball
//! centred over the hip, which stood over the back and beside the trunk as a lump. The sizes are
//! design rules.

use bevy::math::Vec3;

use super::super::girth::girth;
use super::super::{Body, Part};
use super::Mass;
use super::donor::Donor;
use super::masses::inside;
use super::tune::{
    FLIGHT, GIRDLE_END, GIRDLE_HIGH, GIRDLE_IN, GIRDLE_LONG, GIRDLE_LOW, GIRDLE_PROUD,
    GIRDLE_THICK, RISE,
};

/// Returns the shoulder or the haunch of donor share `share` over the hip `hip`, in the frame of the
/// torso of `body`: a slab against the side of the trunk there, toward the middle of the body from the
/// hip, from [`GIRDLE_LOW`] under the hip up to [`GIRDLE_HIGH`] of the back line.
fn slab(body: &Body, torso: &Part, hip: Vec3, share: f32) -> Mass {
    let half = (0.5 * torso.size).max(Vec3::splat(1e-4));
    let along = hip.z / half.z - GIRDLE_IN * hip.z.signum();
    let section = girth(torso, body.trunk.as_ref(), along);
    let low = hip.y / half.y - GIRDLE_LOW;
    let high = (GIRDLE_HIGH * section.top).max(low + 0.1);
    let (middle, tall) = (0.5 * (low + high), 0.5 * (high - low));
    let thick = GIRDLE_THICK * share;
    let out = (section.width(middle) - thick + GIRDLE_PROUD * share).max(0.0);
    let long = (GIRDLE_LONG * share)
        .min(GIRDLE_END - along.abs())
        .max(0.05);
    let at = Vec3::new(hip.x.signum() * out, middle, along) * half;
    inside(torso, 0, at, Vec3::new(thick, tall, long) * half)
}

/// Adds the shoulders over the front hips and the haunches over the hind ones, on the torso. A
/// two-legged body has haunches only, and the middle legs of a six-legged one carry neither.
pub fn girdles(body: &Body, donor: &Donor, out: &mut Vec<Mass>) {
    let torso = body.parts[0];
    let last = body.legs.iter().map(|l| l.rank).max().unwrap_or(0);
    for leg in &body.legs {
        let share = match leg.rank {
            rank if rank == last => donor.haunch,
            0 => donor.shoulder,
            _ => 0.0,
        };
        let thigh = leg.bones.first().map(|&b| body.parts[usize::from(b)]);
        let Some(thigh) = thigh.filter(|t| t.parent == Some(0) && share > 0.0) else {
            continue;
        };
        out.push(slab(body, &torso, thigh.socket, share));
    }
}

/// Adds the flight muscles at the wing roots of a flyer, on the torso: a ball over each root.
pub fn wings(body: &Body, donor: &Donor, out: &mut Vec<Mass>) {
    let torso = body.parts[0];
    let half = 0.5 * torso.size;
    let roots = body.wings.iter().flat_map(|w| w.parts);
    for root in roots.filter(|_| donor.shoulder > 0.0) {
        let at = body.parts[usize::from(root)].socket + Vec3::Y * RISE * half.y;
        out.push(inside(&torso, 0, at, half * FLIGHT * donor.shoulder));
    }
}
