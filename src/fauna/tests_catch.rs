//! Tests of a flight the robot can catch: no animal flees faster than the robot sprints.

use bevy::math::Vec3;

use super::steer::flight;

/// Metres a second the robot sprints at, on foot.
const SPRINT: f32 = 8.5;

/// An animal of any top speed flees straight away from the threat, slower than the robot sprints, and
/// a slow one still at its own share of its top speed.
#[test]
fn no_animal_outruns_a_sprinting_robot() {
    let gap = Vec3::new(3.0, 0.0, 4.0);
    for top in [2.0, 5.6, 10.8, 14.0, 37.0] {
        let run = flight(gap, top);
        assert!(
            run.length() < SPRINT,
            "top {top} m/s fled at {} m/s",
            run.length()
        );
        assert!(run.dot(gap) < 0.0, "top {top} m/s fled towards the threat");
    }
    assert!((flight(gap, 2.0).length() - 1.6).abs() < 1e-5);
}
