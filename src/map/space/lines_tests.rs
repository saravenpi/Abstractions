//! Map tests: the orbits of the 3D view pass through their body and turn around what it
//! orbits.

use std::f32::consts::FRAC_PI_2;

use bevy::math::DVec3;

use super::{parent, point, ring};
use crate::computer::Target;
use crate::map::space::eye::Eye;
use crate::map::space::rig::{body, system};
use crate::map::space::tune::RING_POINTS;
use crate::space::UniPos;
use crate::universe::StarId;

/// Returns a camera straight above the origin, `dist` metres from it.
fn above(dist: f64) -> Eye {
    Eye {
        focus: UniPos::default(),
        yaw: 0.0,
        pitch: FRAC_PI_2,
        dist,
    }
}

/// A moon orbits its planet, a planet its star, and a star nothing.
#[test]
fn a_body_orbits_its_parent() {
    let star = Target::Star(StarId::default());
    assert_eq!(
        parent(Target::Body(body(1, 2))),
        Some(Target::Body(body(1, 0)))
    );
    assert_eq!(parent(Target::Body(body(1, 0))), Some(star));
    assert_eq!(parent(star), None);
}

/// The orbit of a planet is centred on its star, starts on the planet and keeps its distance
/// all the way around. From too far to tell it from its star it is not drawn, and the orbit of
/// a moon shows only from close.
#[test]
fn an_orbit_passes_through_its_body() {
    let lines = system();
    let (centre, arm) = ring(&lines[1], &lines, &above(1.0e12)).unwrap();
    assert_eq!(centre, lines[0].at);
    assert!(point((centre, arm), 0).distance(lines[1].at) < 1.0);
    let quarter = point((centre, arm), RING_POINTS / 4) - centre;
    assert!((quarter.length() - 1.0e11).abs() < 1.0);
    assert!(quarter.dot(DVec3::X).abs() < 1.0 && quarter.y == 0.0);
    assert!(ring(&lines[1], &lines, &above(1.0e16)).is_none());
    assert!(ring(&lines[2], &lines, &above(1.0e12)).is_none());
    let close = Eye {
        focus: lines[1].at,
        ..above(4.0e9)
    };
    assert!(ring(&lines[2], &lines, &close).is_some());
    assert!(ring(&lines[0], &lines, &close).is_none());
}
