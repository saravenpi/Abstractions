//! Tests of joint life and wear counting.

use super::rig::{earth, example};
use super::*;
use crate::craft::matter::Mineral;

/// A bound head lasts longer than a bare friction fit, and a missing counterweight never breaks.
#[test]
fn bindings_hold_heads() {
    let bound = example(Form::Edge, Mineral::Flint.material());
    let bare = Build {
        binding: None,
        ..bound
    };
    let (a, b) = (
        lives(&bound, &swing(&bound, &earth())),
        lives(&bare, &swing(&bare, &earth())),
    );
    assert!(a[Joint::Head as usize] > b[Joint::Head as usize]);
    assert!(a[Joint::Counterweight as usize] > 1.0e9);
}

/// Wear counts blows, breaks at the weakest joint, and a repair starts that joint again.
#[test]
fn builds_break_at_the_weakest_joint() {
    let lives = [500.0, f32::INFINITY, 3.0, 40.0];
    let mut wear = Wear::default();
    assert_eq!(wear.weakest(&lives), Joint::Edge);
    (0..3).for_each(|_| wear.hit());
    assert_eq!(wear.broken(&lives), Some(Joint::Edge));
    wear.repair(Joint::Edge);
    assert_eq!(wear.broken(&lives), None);
    assert_eq!(wear.weakest(&lives), Joint::Edge);
}
