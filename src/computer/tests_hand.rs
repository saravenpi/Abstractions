//! Computer tests: the wheel by lines, the swipe by pixels, the pinch, the zoom keys, the
//! drift after a drag and the pan keys. The drag and the swipe on the diagram are tested with
//! it, in `crate::map::screen::diagram`.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use super::coast::{STOP, keyed};
use super::*;

/// Returns one frame of scrolling by `delta` in `unit`.
fn scroll(unit: MouseScrollUnit, delta: Vec2) -> AccumulatedMouseScroll {
    AccumulatedMouseScroll { unit, delta }
}

/// A line of the wheel zooms by one notch, a swipe of two fingers zooms nothing and pans by its
/// pixels, a pinch zooms by the share it grew, and a zoom key held a second is worth a few
/// notches, none while something is typed.
#[test]
fn the_wheel_zooms_and_the_trackpad_pans() {
    let wheel = scroll(MouseScrollUnit::Line, Vec2::Y);
    assert_eq!((turn(&wheel), super::swipe(&wheel)), (1.0, Vec2::ZERO));
    let swiped = scroll(MouseScrollUnit::Pixel, Vec2::new(12.0, -30.0));
    assert_eq!(
        (turn(&swiped), super::swipe(&swiped)),
        (0.0, Vec2::new(12.0, -30.0))
    );
    let hand = Hand {
        pinch: 0.15,
        ..default()
    };
    let notches = hand.notches(0.0);
    assert!((ZOOM_STEP.powf(notches) - 1.15).abs() < 1e-4);
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::Equal);
    assert_eq!(zoom_keys(&keys, true, 1.0), KEY_ZOOM);
    assert_eq!(zoom_keys(&keys, false, 1.0), 0.0);
}

/// A fast drag leaves the map drifting, and the drift dies down to a stop within a second or
/// two of frames. A still pointer at the end of a drag leaves no drift.
#[test]
fn a_drag_drifts_on_and_slows_to_a_stop() {
    let mut hand = Hand::default();
    for _ in 0..10 {
        hand.follow(Vec2::new(10.0, 0.0), 1.0 / 60.0);
    }
    assert!(hand.drift.x > 400.0 && hand.drift.y == 0.0);
    let mut moved = Vec2::ZERO;
    for _ in 0..120 {
        moved += hand.coast(Vec2::ZERO, 1.0 / 60.0);
    }
    assert!(moved.x > 50.0 && moved.x < 200.0 && hand.drift == Vec2::ZERO);
    for _ in 0..30 {
        hand.follow(Vec2::new(10.0, 0.0), 1.0 / 60.0);
    }
    for _ in 0..30 {
        hand.follow(Vec2::ZERO, 1.0 / 60.0);
    }
    assert!(hand.drift.length() < STOP);
}

/// W, A, S and D pan and the arrows never do: they move the selection. W shows what is
/// north, so it moves the picture down. The arrows panned while the pointer was over the old
/// map, which made them do two things.
#[test]
fn the_pan_keys_move_the_picture() {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyW);
    assert_eq!(keyed(&keys), Vec2::Y);
    keys.press(KeyCode::ArrowLeft);
    assert_eq!(keyed(&keys), Vec2::Y);
    let mut hand = Hand::default();
    let step = hand.coast(keyed(&keys), 0.5);
    assert!(step.y > 0.0 && step.x == 0.0);
    keys.release_all();
    assert_eq!(keyed(&keys), Vec2::ZERO);
}
