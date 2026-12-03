//! Tests of the shared footing rules.

use bevy::prelude::*;

use super::footing::{
    BUFFER, COYOTE, DOWNHILL, HYSTERESIS, SLIDE_CAP, SNAP, UPHILL, WALKABLE, landing, landing_in,
    least, pace, reach, rise, slide,
};

/// The coyote time and the jump buffer last at least a tenth of a second.
const _: () = assert!(COYOTE >= 0.1 && BUFFER >= 0.1);

/// Returns the unit normal of ground falling away at `degrees` along -Z.
fn falling(degrees: f32) -> Vec3 {
    Quat::from_rotation_x(-degrees.to_radians()) * Vec3::Y
}

/// The steepest walkable slope is 50 degrees, a rise of 1.2, and ground already stood on holds a
/// body four degrees further, so a 55 degree slope is never ground.
#[test]
fn ground_is_gained_at_fifty_degrees_and_lost_four_past() {
    assert!((WALKABLE.acos().to_degrees() - 50.2).abs() < 0.1);
    assert!((rise() - 1.2).abs() < 0.01);
    let kept = least(true).acos().to_degrees();
    assert!((kept - 50.2 - HYSTERESIS).abs() < 0.1, "kept to {kept}");
    assert!(falling(52.0).y < least(false) && falling(52.0).y >= least(true));
    assert!(falling(55.0).y < least(true));
}

/// Uphill a 30 degree slope slows the walk by a fifth, downhill it speeds it by a twentieth, and
/// across it nothing changes.
#[test]
fn slopes_slow_the_climb_and_hasten_the_descent() {
    let normal = falling(30.0);
    let up = pace(Vec3::Z, normal);
    let down = pace(Vec3::NEG_Z, normal);
    assert!((up - (1.0 - UPHILL * 0.5)).abs() < 1e-4, "uphill {up}");
    assert!(
        (down - (1.0 + DOWNHILL * 0.5)).abs() < 1e-4,
        "downhill {down}"
    );
    assert!((pace(Vec3::X, normal) - 1.0).abs() < 1e-4);
    assert!((pace(Vec3::Z, Vec3::Y) - 1.0).abs() < 1e-6);
}

/// The snap reaches further only when a step over a crest at that speed drops further, and a fall
/// lands only within one frame of it.
#[test]
fn the_snap_grows_with_speed_and_landing_needs_a_touch() {
    assert_eq!(reach(5.0, 1.0 / 60.0), SNAP);
    assert!((reach(8.5, 0.05) - 8.5 * 0.05 * rise()).abs() < 1e-5);
    assert!((landing(0.0, 1.0 / 60.0, 0.03) - 0.05).abs() < 1e-6);
    assert!((landing(6.0, 0.05, 0.03) - 0.35).abs() < 1e-5);
    assert!((landing(-3.0, 0.05, 0.03) - 0.05).abs() < 1e-6);
    assert!((landing_in(4.9, 0.0, 9.8) - 1.0).abs() < 1e-4);
    assert!((landing_in(0.0, 4.9, 9.8) - 1.0).abs() < 1e-4);
    assert!(landing_in(0.3, -4.0, 9.8) < BUFFER);
}

/// A body on a 55 degree slope slides down it, along it, and never faster than the cap; on a slope
/// whose friction holds it, it gains no speed.
#[test]
fn a_slide_runs_downhill_and_is_capped() {
    let normal = falling(55.0);
    let mut velocity = Vec3::ZERO;
    for _ in 0..600 {
        velocity = slide(velocity, normal, (9.81, 1.0 / 60.0));
        assert!(
            velocity.dot(normal).abs() < 1e-3,
            "{velocity} leaves the slope"
        );
    }
    assert!(velocity.z < 0.0 && velocity.y < 0.0, "{velocity}");
    assert!((velocity.length() - SLIDE_CAP).abs() < 1e-3);
    let gentle = falling(10.0);
    assert_eq!(slide(Vec3::ZERO, gentle, (9.81, 0.1)), Vec3::ZERO);
}

/// A body pushed straight into a 55 degree slope, or across and into it, slides down or across
/// it and never up it.
#[test]
fn a_slide_never_climbs() {
    let normal = falling(55.0);
    for push in [Vec3::Z * 6.0, Vec3::new(3.0, 2.0, 6.0)] {
        let slid = slide(push, normal, (9.81, 1.0 / 60.0));
        assert!(slid.y <= 0.0, "{push} slid to {slid}");
        assert!(slid.dot(normal).abs() < 1e-3, "{slid} leaves the slope");
    }
}
