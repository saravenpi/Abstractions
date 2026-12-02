//! Map tests: the camera of the 3D view of space projects, turns, zooms, pans and eases.

use std::f32::consts::FRAC_PI_2;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Eye;
use crate::computer::SIZE;
use crate::map::space::draw::to_map;
use crate::map::space::tune::{FARTHEST, NEAREST, PITCH_MIN};
use crate::space::UniPos;

/// Returns a camera a million kilometres from its focus, straight above it with north up.
fn above() -> Eye {
    Eye {
        focus: UniPos::default(),
        yaw: 0.0,
        pitch: FRAC_PI_2,
        dist: 1.0e9,
    }
}

/// The focus is drawn in the middle of the map. From straight above, east is to the right and
/// north, which is -Z, is up, as on the flat chart. A point twice as far from the camera is
/// drawn half as far from the middle.
#[test]
fn the_camera_projects_like_the_flat_chart_from_above() {
    let eye = above();
    let (middle, _) = eye.project(eye.focus).unwrap();
    assert!(middle.length() < 1.0e-6);
    assert!(to_map(middle).distance(Vec2::splat(0.5 * SIZE)) < 1.0e-3);
    let (east, per) = eye.project(eye.focus + DVec3::X * 1.0e8).unwrap();
    assert!(east.x > 0.0 && east.y.abs() < 1.0e-6);
    let (north, _) = eye.project(eye.focus + DVec3::NEG_Z * 1.0e8).unwrap();
    assert!(north.y > 0.0 && north.x.abs() < 1.0e-6);
    assert!((east.x - north.y).abs() < 1.0e-6);
    let below = DVec3::new(1.0e8, -1.0e9, 0.0);
    let (deep, _) = eye.project(eye.focus + below).unwrap();
    assert!((deep.x - 0.5 * east.x).abs() < 1.0e-6);
    assert!((per * eye.metres() - 1.0).abs() < 1.0e-9);
}

/// What is behind the camera is not drawn, and nothing is before the view was framed.
#[test]
fn nothing_behind_the_camera_is_drawn() {
    let eye = above();
    assert!(eye.project(eye.focus + DVec3::Y * 2.0e9).is_none());
    assert!(eye.project(eye.focus + DVec3::Y * 0.5e9).is_some());
    assert!(Eye::default().project(UniPos::default()).is_none());
}

/// The same picture comes out a light-year from the origin as at it: places are measured from
/// the focus, so the size of the universe costs no precision.
#[test]
fn the_picture_does_not_depend_on_where_the_focus_is() {
    let near = above();
    let far = Eye {
        focus: near.focus + DVec3::splat(9.46e15),
        ..near
    };
    let offset = DVec3::new(3.0e7, 0.0, -4.0e7);
    let (here, _) = near.project(near.focus + offset).unwrap();
    let (there, _) = far.project(far.focus + offset).unwrap();
    assert!(here.distance(there) < 1.0e-4, "{here} {there}");
}

/// The zoom stops at both ends, the camera never goes under the plane of the orbits or past
/// straight above, and a pan moves the picture by the map units asked.
#[test]
fn the_hands_stay_inside_the_limits() {
    let eye = above();
    assert_eq!(eye.zoomed(1.0e3).dist, NEAREST);
    assert_eq!(eye.zoomed(-1.0e3).dist, FARTHEST);
    assert!(eye.zoomed(1.0).dist < eye.dist && eye.zoomed(-1.0).dist > eye.dist);
    assert_eq!(eye.turned(Vec2::Y * 1.0e4).pitch, FRAC_PI_2);
    assert_eq!(eye.turned(Vec2::NEG_Y * 1.0e4).pitch, PITCH_MIN);
    let moved = eye.panned(Vec2::new(10.0, 0.0));
    let (point, _) = moved.project(eye.focus).unwrap();
    assert!((to_map(point).x - (0.5 * SIZE + 10.0)).abs() < 1.0e-2);
}

/// The camera eases to its goal and lands on it exactly, and takes it at once when the view
/// was not framed yet.
#[test]
fn the_camera_eases_onto_its_goal() {
    let goal = Eye {
        focus: UniPos::default() + DVec3::X * 5.0e9,
        dist: 1.0e12,
        ..above()
    };
    assert_eq!(Eye::default().eased(goal, 0.016), goal);
    let mut eye = above();
    let first = eye.eased(goal, 0.016);
    assert!(first.dist > eye.dist && first.dist < goal.dist);
    for _ in 0..400 {
        eye = eye.eased(goal, 0.016);
    }
    assert_eq!(eye, goal);
}
