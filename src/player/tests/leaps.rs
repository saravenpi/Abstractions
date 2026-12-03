//! Jumps in the real controller: one the snap never cuts, and one pressed just before landing.

use super::footing::{FLAT, HALF, frame, put, world};
use crate::sim::Intent;

/// Returns the highest the soles of a body rise in a standing jump on flat ground, stepped `fps`
/// times a second, and checks that they never drop while the body still rises. At the top of the
/// arc a body rising slower than a tenth of a millimetre a frame is not moved at all by move and
/// slide, so a frame there may leave it where it was, never lower.
fn jumped(fps: f64) -> f32 {
    let mut app = world(fps, None);
    put(&mut app, (None, 0.0), 0.02);
    (0..10).for_each(|_| _ = frame(&mut app, &[]));
    let mut last = frame(&mut app, &[Intent::Jump]).0.y;
    let mut top = last;
    for index in 0..(fps as usize) {
        let (at, motion) = frame(&mut app, &[]);
        if motion.velocity.y > 0.0 {
            assert!(
                at.y >= last,
                "frame {index} at {fps} fps: pulled down to {at}"
            );
        }
        (last, top) = (at.y, top.max(at.y));
    }
    top - FLAT - HALF
}

/// A standing jump rises as high at 30 frames a second as at 144, within three percent: the
/// snap that keeps a walking body on the ground never pulls it back down.
#[test]
fn a_jump_is_never_cut_by_the_snap() {
    let (slow, fast) = (jumped(30.0), jumped(144.0));
    assert!(fast > 0.5, "rose {fast} m");
    assert!(
        (slow - fast).abs() < 0.03 * fast,
        "{slow} m at 30 fps, {fast} m at 144"
    );
}

/// A jump pressed once while the body falls the last 30 centimetres to the ground jumps as it
/// lands, and never opens the wingsuit.
#[test]
fn a_jump_pressed_just_before_landing_jumps_on_landing() {
    let mut app = world(60.0, None);
    put(&mut app, (None, 0.0), 1.0);
    let (mut pressed, mut rose) = (false, false);
    for _ in 0..90 {
        let (at, motion) = frame(&mut app, &[]);
        let late = !pressed && motion.velocity.y < 0.0 && at.y - FLAT - HALF < 0.3;
        if late {
            frame(&mut app, &[Intent::Jump]);
            pressed = true;
        }
        rose |= pressed && motion.velocity.y > 2.0;
        assert!(!motion.wings, "the wings opened");
    }
    assert!(pressed && rose, "pressed {pressed}, jumped {rose}");
}
