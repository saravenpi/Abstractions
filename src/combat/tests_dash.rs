//! Tests of the dash curve: it covers its reach step by step, and a step past its end hands over
//! at the exit speed, never at a standstill.

use super::dash::over;
use super::tune::{DODGE_EXIT, DODGE_REACH, DODGE_TIME};

/// Thirty steps a second cover the reach, and a step that starts a hair before the end, as the
/// sum of frame times leaves it, or after it moves at the exit speed.
#[test]
fn a_dash_hands_over_at_its_exit_speed() {
    let dt = 1.0 / 30.0;
    let steps = (DODGE_TIME / dt).round() as usize;
    let reach: f32 = (0..steps).map(|k| over(k as f32 * dt, dt)).sum();
    assert!((reach - DODGE_REACH).abs() < 1e-3, "covered {reach} m");
    for age in [DODGE_TIME - 1e-6, DODGE_TIME, DODGE_TIME + 0.1] {
        let speed = over(age, dt) / dt;
        assert!((speed - DODGE_EXIT).abs() < 0.05, "{speed} m/s at {age} s");
    }
}
