//! Tests of the stroke of a blade: the blade at a share of its move, and the sweep of a blade
//! swung from the shoulder along its arc.

use bevy::prelude::*;

use super::sweep::{Stroke, sweep, swing};
use super::tests::{target, turned};

/// The blade halfway through a turn lies on the arc, as long as it was.
#[test]
fn the_blade_turns_about_its_grip() {
    let middle = Stroke::line(turned(1.0, 1.0), turned(-1.0, 1.0)).at(0.5);
    assert!(middle[1].distance(Vec3::NEG_Z) < 1e-4, "{:?}", middle[1]);
}

/// A blade held along the arm swings 120 degrees about the shoulder between two frames. Its tip
/// passes through a small target in the middle of the arc; swept with the grip on a line, the
/// blade cuts the corner and passes a quarter metre inside it.
#[test]
fn a_blade_swung_from_the_shoulder_follows_its_arc() {
    let arm = |angle: f32| [turned(angle, 0.5)[1], turned(angle, 1.0)[1]];
    let (was, now) = (arm(1.05), arm(-1.05));
    let pad = 0.02;
    assert!(sweep(was, now, &target(), pad).is_none());
    let stroke = Stroke {
        was,
        now,
        about: [Vec3::ZERO; 2],
    };
    let met = swing(&stroke, &target(), pad).expect("the tip passes through it");
    assert!((met.share - 0.5).abs() < 0.1, "{}", met.share);
}
