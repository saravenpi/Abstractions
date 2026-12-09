//! A small moon moves with its planet at tens of kilometres a second, and its carry bends a straight course by
//! more than the moon's own lock. The drive must not drop on that course, and a course that really misses the
//! moon still drops.

use bevy::math::{DQuat, DVec3};

use super::hold;
use crate::ship::Ship;
use crate::ship::helm::Helm;
use crate::ship::warp::Warp;
use crate::ship::wells::{PLANET_LOCK, Well};
use crate::space::Frame;
use crate::universe::StarId;

/// Radius of the moon in metres: a small one, whose lock is a few tens of kilometres.
const RADIUS: f64 = 3.0e4;

/// Speed of the moon in metres per second: the orbit of its planet around the star.
const SPEED: f64 = 3.1e4;

/// Hill radius of the moon in metres.
const HILL: f64 = 6.4e6;

/// Returns the moon at the origin of the frame of the ship, moving at [`SPEED`] along +Y.
fn moon() -> Vec<Well> {
    vec![Well {
        pos: DVec3::ZERO,
        vel: DVec3::Y * SPEED,
        mu: 0.0,
        radius: RADIUS,
        lock: RADIUS * PLANET_LOCK,
        hill: HILL,
    }]
}

/// Returns a ship in warp 2000 km out on the +X side of the moon, its nose on the moon.
fn flying() -> Ship {
    let rot = DQuat::from_rotation_arc(DVec3::NEG_Z, DVec3::NEG_X);
    let mut ship = Ship::at_rest(Frame::System(StarId::default()), DVec3::X * 2.0e6, rot);
    ship.warp = Warp::Active { speed: 1.0e6 };
    ship
}

/// Returns whether [`hold`] drops the drive of the flying ship on the course `to`, a point of the moon's lock.
fn drops(to: DVec3) -> bool {
    let mut helm = Helm::default();
    hold(
        &mut flying(),
        (&mut helm, &mut None),
        &moon(),
        (to, RADIUS * 1.02, None),
    );
    helm.warp
}

/// A course 40 km off the moon, inside the 62 km the moon's carry can bend it in a ramp, keeps the drive; the
/// same course 400 km off does not.
#[test]
fn a_moon_carry_does_not_drop_a_straight_course() {
    assert!(!drops(DVec3::new(-2.0e6, 4.0e4, 0.0)));
    assert!(drops(DVec3::new(-2.0e6, 4.0e5, 0.0)));
}
