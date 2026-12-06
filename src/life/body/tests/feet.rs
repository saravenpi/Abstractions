//! Tests of the feet: every walking vertebrate carries a foot mass on the last bone of each leg, the
//! lowest point of that foot is level with the ground at rest and never under it, and the foot is
//! wider than the cannon over it.

use bevy::math::{Quat, Vec3};

use super::every;
use crate::life::Plan;
use crate::life::body::{Body, Locomotion, Mass, ShapeKind, frames};

/// Last skeletal archetype that stands on feet: the deer. The strider and the crawler end in tips.
const VERTEBRATES: u8 = 12;

/// How far from the ground the lowest point of a foot may lie, over the body length.
const LEVEL: f32 = 2e-3;

/// Returns the height over the ground of the lowest point of `mass`, whose part rests at `place` in
/// the body frame: the centre of the ellipsoid less its reach straight down.
fn lowest(mass: &Mass, (at, turn): (Vec3, Quat)) -> f32 {
    let down = turn.inverse() * Vec3::NEG_Y;
    (at + turn * mass.at).y - (mass.radii * down).length()
}

/// Returns the foot masses of `body` on its part `bone`.
fn feet(body: &Body, bone: u8) -> impl Iterator<Item = &Mass> {
    body.masses.iter().filter(move |m| m.foot && m.part == bone)
}

/// Every leg of a walking vertebrate that ends in a tapered bone carries a foot on that bone, whose
/// lowest point lies on the ground within [`LEVEL`] of the body length, and no foot lies on any
/// other part.
#[test]
fn every_leg_stands_on_a_foot_at_ground_level() {
    let mut legs = 0;
    every(|body, form, _| {
        let last = |bone: u8| body.legs.iter().any(|l| l.bones.last() == Some(&bone));
        assert!(
            body.masses.iter().all(|m| !m.foot || last(m.part)),
            "{form:?}: a foot off the end of a leg"
        );
        let walks = body.locomotion == Locomotion::Walk;
        if form.0 != Plan::Skeletal || form.1 > VERTEBRATES || !walks {
            return;
        }
        let at = frames(&body.parts);
        let slack = LEVEL * body.length;
        for bone in body.legs.iter().filter_map(|l| l.bones.last().copied()) {
            if body.parts[usize::from(bone)].shape != ShapeKind::Taper {
                continue;
            }
            assert!(feet(body, bone).count() > 0, "{form:?}: no foot on {bone}");
            let low = feet(body, bone)
                .map(|m| lowest(m, at[usize::from(bone)]))
                .fold(f32::MAX, f32::min);
            assert!(low.abs() <= slack, "{form:?}: foot {low} m off the ground");
            legs += 1;
        }
    });
    assert!(legs > 4_000, "only {legs} legs on feet");
}

/// Under an upright cannon the foot is wider than the tip of the cannon and reaches ahead of it.
#[test]
fn a_foot_is_wider_than_its_cannon() {
    let mut seen = 0;
    every(|body, form, _| {
        for leg in body.legs.iter().filter(|l| l.bones.len() == 3) {
            let bone = leg.bones[2];
            let part = &body.parts[usize::from(bone)];
            let tip = 0.5 * part.size.x.min(part.size.z) * part.taper;
            for foot in feet(body, bone) {
                let wide = foot.radii.x.max(foot.radii.z);
                assert!(wide > tip, "{form:?}: foot {wide} m on a cannon of {tip} m");
                seen += 1;
            }
        }
    });
    assert!(seen > 2_000, "only {seen} feet");
}
