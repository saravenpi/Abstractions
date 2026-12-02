//! Tests of where an animal in a fight keeps itself: at rest it closes to its strike as before, a
//! waiting one backs off to its ring and circles there, and a planted one does not move.

use bevy::math::Vec3;

use super::stand::{Stand, keep};
use crate::fauna::motion::Detail;
use crate::fauna::steer::Pace;

/// Returns the pace of an animal of top speed 6 m/s whose strike reaches 1.5 m.
fn pace() -> Pace {
    Pace {
        gravity: 9.8,
        top: 6.0,
        detail: Detail::Full,
        strike: 1.5,
        sea: f32::NEG_INFINITY,
        robot: (Vec3::ZERO, false),
    }
}

/// An animal at rest in a fight closes on a far robot and stops at its strike; one nearer than its
/// strike does not back off.
#[test]
fn at_rest_it_closes_to_its_strike() {
    let at_rest = Stand::default();
    let far = keep(Vec3::new(0.0, 0.0, -8.0), &pace(), &at_rest);
    assert!(far.z < 0.0 && far.x.abs() < 1e-6, "{far:?}");
    assert_eq!(
        keep(Vec3::new(0.0, 0.0, -1.0), &pace(), &at_rest),
        Vec3::ZERO
    );
}

/// A waiting animal inside its ring backs away from the robot while it circles, never faster than
/// its top speed, and a planted animal keeps still.
#[test]
fn a_waiting_animal_backs_off_and_circles() {
    let waiting = Stand {
        hold: 3.0,
        side: 0.3,
        ..Stand::default()
    };
    let gap = Vec3::new(0.0, 0.0, -2.0);
    let way = keep(gap, &pace(), &waiting);
    assert!(way.z > 0.0, "it did not back off: {way:?}");
    assert!(way.x.abs() > 0.5, "it did not circle: {way:?}");
    assert!(way.length() <= 6.0 + 1e-4);
    let planted = Stand {
        still: true,
        ..waiting
    };
    assert_eq!(keep(gap, &pace(), &planted), Vec3::ZERO);
}
