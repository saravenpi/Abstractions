//! The roar of the largest animal: it rears a little and lifts its head as it fills its chest, then
//! thrusts the head out and down with the jaw wide, the chest still swollen, and settles.

use super::brace::Brace;
use super::curve::Swing;
use super::curve::tune::ROAR;

/// Returns the brace of a roar at `swing`: the head lifted by [`ROAR`] as the body loads, then
/// thrust out along the neck and dropped as it is thrown, the jaw open through both, the chest
/// swelling with the breath and holding it through the cry.
pub fn roar(swing: Swing) -> Brace {
    let (lift, thrust, reach, rear, swell) = ROAR;
    let full = swing.load.max(swing.thrown.min(1.0));
    Brace {
        pitch: rear * swing.load,
        neck: lift * swing.load - thrust * swing.thrown,
        reach: reach * swing.thrown,
        gape: full,
        swell: swell * full,
        ..Brace::default()
    }
    .sane()
}
