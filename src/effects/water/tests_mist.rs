//! Tests of the look of the spray: flecks stretched along their flight like drops, and a lit mist over
//! them, never cards.

use bevy::prelude::*;

use super::drops::{Drop, face};
use super::throw::{Spot, mist};
use super::tune::MAX_THROWN;
use crate::effects::Look;
use crate::effects::eye::Eye;

/// A spray fleck flying across the view is drawn longer along its flight than across it; a bubble
/// stays round.
#[test]
fn spray_flecks_stretch_along_their_flight() {
    let eye = Eye::default();
    let at = Vec3::new(0.0, 0.0, -10.0);
    let flying = Drop {
        velocity: Vec3::X * 20.0,
        ..Drop::default()
    };
    let (turn, scale) = face(&flying, 0.09, &eye, at);
    assert!(scale.y > 4.0 * scale.x, "{scale}");
    assert!((turn * Vec3::Y).dot(Vec3::X) > 0.99);
    let bubble = Drop {
        bubble: true,
        ..flying
    };
    assert_eq!(face(&bubble, 0.05, &eye, at).1, Vec3::new(0.05, 0.05, 1.0));
}

/// Spray raises one lit puff of white mist over it, larger for more flecks, and none without flecks.
#[test]
fn spray_raises_a_lit_mist() {
    let spot = Spot {
        at: Vec3::Y * 2.0,
        up: Vec3::Y,
        height: 2.0,
        gravity: 9.81,
        velocity: Vec3::X * 60.0,
        size: 8.0,
        now: 0.0,
    };
    assert!(mist(&spot, 0).is_none());
    let few = mist(&spot, 2).expect("mist");
    let many = mist(&spot, MAX_THROWN).expect("mist");
    assert_eq!(many.look, Look::Gas);
    assert!(many.radius > few.radius && many.velocity.x > 0.0);
    assert!(many.at.y > spot.surface().y);
}

/// The mist over the spray is as wide whatever the height of its source: the patch of sea under it
/// sets it, so a source high over the water never raises a wide cloud far under it.
#[test]
fn spray_mist_ignores_the_height() {
    let low = Spot {
        at: Vec3::Y * 2.0,
        up: Vec3::Y,
        height: 2.0,
        gravity: 9.81,
        velocity: Vec3::X * 60.0,
        size: 9.0,
        now: 0.0,
    };
    let high = Spot {
        at: Vec3::Y * 60.0,
        height: 60.0,
        ..low
    };
    let (near, far) = (mist(&low, MAX_THROWN), mist(&high, MAX_THROWN));
    let radius = |puff: Option<crate::effects::Puff>| puff.expect("mist").radius;
    assert_eq!(radius(near), radius(far));
    assert!(radius(far) <= 0.5 * high.size);
}
