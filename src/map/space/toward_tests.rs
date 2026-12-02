//! Map tests: the wheel of the 3D view zooms toward the pointer, a level fades as the zoom
//! carries the camera out of it, and north turns with the camera.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::computer::SIZE;
use crate::map::space::draw::to_map;
use crate::map::space::eye::Eye;
use crate::map::space::tune::FADE_FROM;
use crate::space::UniPos;

/// Returns a camera a million kilometres from its focus, tilted and turned.
fn tilted() -> Eye {
    Eye {
        focus: UniPos::default(),
        yaw: 0.4,
        pitch: 0.7,
        dist: 1.0e9,
    }
}

/// The wheel zooms toward the pointer: the point under the pointer stays under it notch after
/// notch, in and out, and so does a ball off the plane of the focus the zoom is aimed at, while
/// the middle of the map moves.
#[test]
fn the_wheel_keeps_the_point_under_the_pointer() {
    let eye = tilted();
    let pointer = Vec2::new(0.8 * SIZE, 0.3 * SIZE);
    let held = eye.pointed(pointer);
    let (drawn, _) = eye.project(held).unwrap();
    assert!(to_map(drawn).distance(pointer) < 1.0e-2);
    let ball = held + DVec3::new(0.0, 2.0e8, 1.0e8);
    let (ball_drawn, _) = eye.project(ball).unwrap();
    for notches in [1.0, 3.0, -2.0] {
        let closer = eye.zoomed_at(notches, held);
        let (now, _) = closer.project(held).unwrap();
        assert!(to_map(now).distance(pointer) < 1.0e-2, "{notches}");
        let toward = eye.zoomed_at(notches, ball);
        let (seen, _) = toward.project(ball).unwrap();
        assert!(seen.distance(ball_drawn) < 1.0e-5, "{notches}");
        assert!(closer.focus.distance(eye.focus) > 0.0);
    }
}

/// The rows of a level show whole while the camera is well inside it, fade as it nears the way
/// out and are gone at the edge. A level with no way out never fades.
#[test]
fn a_level_fades_on_the_way_out() {
    let at = |dist: f64| Eye { dist, ..tilted() };
    let leave = Some(1.0e12);
    assert_eq!(at(FADE_FROM * 1.0e12).fade(leave), 1.0);
    let half = at(0.5 * (1.0 + FADE_FROM) * 1.0e12).fade(leave);
    assert!((half - 0.5).abs() < 1.0e-3, "{half}");
    assert_eq!(at(1.0e12).fade(leave), 0.0);
    assert_eq!(at(1.0e20).fade(None), 1.0);
}

/// From straight above with yaw 0, north is up. Turned a quarter, it points to the side, and
/// turned half way round it points down.
#[test]
fn north_turns_with_the_camera() {
    let eye = |yaw: f32| Eye {
        yaw,
        pitch: FRAC_PI_2,
        ..tilted()
    };
    assert!(eye(0.0).north().abs() < 1.0e-5);
    assert!((eye(FRAC_PI_2).north() - FRAC_PI_2).abs() < 1.0e-5);
    assert!((eye(PI).north().abs() - PI).abs() < 1.0e-5);
}
