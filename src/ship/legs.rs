//! The legs of the landing gear as parts of the ship: each one telescopes up into the hull as
//! the gear folds, and swings back into its bay on a hydraulic curve.

#[cfg(test)]
#[path = "tests_legs.rs"]
mod tests_legs;

use bevy::prelude::*;

use super::body::Ship;
use super::gear::reach;

/// Maximum backward pitch tuck of a folded landing gear leg, in radians.
const TUCK_ANGLE: f32 = 0.65;

/// One leg of the gear, a child of the ship hung from its hinge, scaled along y and pitched
/// along x as it folds.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Leg;

/// Returns the `(scale_y, rotation)` pose of a leg for gear extension `gear` in `0.0..=1.0`.
pub(super) fn pose(gear: f64) -> (f32, Quat) {
    let t = gear.clamp(0.0, 1.0) as f32;
    let ease = t * t * (3.0 - 2.0 * t);
    let length = reach(f64::from(ease)) as f32;
    let tilt = TUCK_ANGLE * (1.0 - ease);
    let rotation = if tilt <= 0.0 {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_x(-tilt)
    };
    (length, rotation)
}

/// Sets the length and tuck angle of every leg of the ship from the extension of its gear, when
/// it changes. The legs of other hulls are left to whatever draws them.
pub fn fold(ship: Single<(Entity, &Ship)>, mut legs: Query<(&ChildOf, &mut Transform), With<Leg>>) {
    let (hull, ship) = *ship;
    let (length, rotation) = pose(ship.gear);
    for (parent, mut leg) in &mut legs {
        if parent.parent() == hull && (leg.scale.y != length || leg.rotation != rotation) {
            leg.scale.y = length;
            leg.rotation = rotation;
        }
    }
}
