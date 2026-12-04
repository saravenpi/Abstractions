//! Tests of the jolt of a blow on stone: the pause grows with the hardness from 0.03 s, the hitstop
//! setting scales it down to nothing, and a break kicks the camera harder than a crack.

use super::jolt::{kick, pause};

/// The pause is 0.03 s plus 0.006 s per degree of Mohs, so corundum pauses longer than soil, and the
/// hitstop setting scales it.
#[test]
fn hitstop_scales_with_mohs() {
    assert!((pause(0.0, 1.0) - 0.03).abs() < 1e-6);
    assert!((pause(9.0, 1.0) - 0.084).abs() < 1e-6);
    assert!(pause(2.0, 1.0) < pause(6.0, 1.0) && pause(6.0, 1.0) < pause(10.0, 1.0));
    assert!((pause(9.0, 0.5) - 0.042).abs() < 1e-6);
    assert_eq!(pause(9.0, 0.0), 0.0);
}

/// Harder stone kicks the camera harder, and the blow that breaks it harder still.
#[test]
fn the_kick_follows_hardness() {
    assert!(kick(2.0, false) < kick(9.0, false));
    assert!(kick(6.0, true) > kick(6.0, false));
    assert_eq!(kick(0.0, true), 0.0);
}
