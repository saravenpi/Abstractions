//! Shared setups of the tests of the hurt layer: the frame, the two manners and a clock.

use super::felt::Felt;
use super::manner::Manner;

/// Seconds of one frame at 120 pictures a second.
pub const FRAME: f32 = 1.0 / 120.0;

/// The settings by default: everything whole, with flashes.
pub const FULL: Manner = Manner {
    strength: 1.0,
    flash: true,
    pulse: true,
};

/// The flashes reduced.
pub const CALM: Manner = Manner {
    strength: 1.0,
    flash: false,
    pulse: false,
};

/// Ages `felt` by `seconds` in frames for a robot at `peril`.
pub fn run(felt: &mut Felt, seconds: f32, peril: f32, manner: Manner) {
    for _ in 0..(seconds / FRAME).round() as usize {
        felt.step(FRAME, peril, manner);
    }
}

/// Asserts that two numbers are within a thousandth.
pub fn near(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-3, "{got} is not {want}");
}
