//! Tests of whether the terrain hides the reflection of an actor: a hill between the actor and the
//! water hides it, a low hill under an actor high above it does not, and an actor in the rock
//! under a hill is hidden. The ground at the shore is tested in `tests_shore`.

use bevy::prelude::*;

use super::occlude::{bounce, hidden};
use super::plane::Plane;

/// The eye 2 m above the water at the origin, looking along -Z.
pub(super) const EYE: Vec3 = Vec3::new(0.0, 2.0, 0.0);

/// The water at height 0, up along +Y.
pub(super) fn water() -> Plane {
    Plane {
        point: Vec3::ZERO,
        up: Vec3::Y,
    }
}

/// The foot, the middle and the top of a robot 2 m tall standing at `foot`.
pub(super) fn robot(foot: Vec3) -> [Vec3; 3] {
    [0.0, 1.0, 2.0].map(|up| foot + Vec3::Y * up)
}

/// A lake 2 m deep from the eye to 50 m ahead, then a plateau 6 m high, with a hill `hill` metres
/// high from 30 m to 40 m ahead in the lake. Returns the height of `at` above that ground.
fn land(hill: f32, at: Vec3) -> f32 {
    let ground = match -at.z {
        z if z > 50.0 => 6.0,
        z if (30.0..=40.0).contains(&z) => hill,
        _ => -2.0,
    };
    at.y - ground
}

/// The eye sees the reflection of a point where the line to the mirrored point crosses the water;
/// a point under the water has none.
#[test]
fn the_reflection_lies_on_the_water_toward_the_mirrored_point() {
    let w = bounce(&water(), EYE, Vec3::new(0.0, 6.0, -60.0)).expect("a point above the water");
    assert!(w.y.abs() < 1e-5, "on the water, at height {}", w.y);
    assert!(
        (w.z + 15.0).abs() < 1e-4,
        "a quarter of the way, at {}",
        w.z
    );
    assert!(bounce(&water(), EYE, Vec3::new(0.0, -1.0, -60.0)).is_none());
}

/// An animal on the plateau with a hill of 12 m between it and the lake in front of the eye does
/// not show in the lake; with no hill it does.
#[test]
fn a_hill_between_the_actor_and_the_water_hides_it() {
    let foot = Vec3::new(0.0, 6.0, -60.0);
    assert!(hidden(&water(), EYE, robot(foot), |at| land(12.0, at)));
    assert!(!hidden(&water(), EYE, robot(foot), |at| land(-2.0, at)));
}

/// A ship 40 m above the plateau still shows over the hill of 12 m.
#[test]
fn an_actor_high_above_a_low_hill_still_shows() {
    let ship = Vec3::new(0.0, 46.0, -60.0);
    assert!(!hidden(&water(), EYE, robot(ship), |at| land(12.0, at)));
}

/// An animal in a cave, 10 m above the water but in the rock of a plateau 20 m high, is hidden.
#[test]
fn an_actor_under_the_ground_is_hidden() {
    let cave = |at: Vec3| at.y - if -at.z > 50.0 { 20.0 } else { -2.0 };
    let foot = Vec3::new(0.0, 10.0, -60.0);
    assert!(hidden(&water(), EYE, robot(foot), cave));
}
