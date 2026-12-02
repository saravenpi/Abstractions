//! The chase of a follower: the velocity a creature driven by another client's snapshots asks its legs
//! for, so that it keeps up with its owner without jumping between standing and walking.

use bevy::math::Vec3;

use super::motion::gait::ramp;

/// Proportional tracking gain (`1 / s`) added on top of snapshot velocity feedforward.
const TRACK_GAIN: f32 = 5.0;

/// Error (metres) below which a nearly stopped follower rests without creeping.
const STILL_GAP: f32 = 0.08;

/// Speed (metres per second) below which a stationary creature aligns toward its synced heading.
pub(super) const STILL_VEL: f32 = 0.05;

/// Error (metres) at which the pull toward the target is full: it fades in from [`STILL_GAP`], so a
/// follower at rest never jumps between standing and walking at half a metre per second.
const CATCH_GAP: f32 = 0.16;

/// Slowest cap (metres per second) on the catch-up of a follower. The cap was 8 m/s for every body,
/// which ran a small animal far past its gallop and threw its feet out of reach.
const CATCH_MIN: f32 = 1.0;

/// Returns the velocity a follower asks for: the owner's velocity `vel` unless the owner stands, plus a
/// pull on the error `err` of `gap` metres that fades in from [`STILL_GAP`] to [`CATCH_GAP`], kept level
/// when `flat`, capped at twice the top speed `top`, the owner's `speed` with room to catch up, or
/// [`CATCH_MIN`].
pub(super) fn chase(
    vel: Vec3,
    err: Vec3,
    (gap, speed): (f32, f32),
    (top, flat): (f32, bool),
) -> Vec3 {
    let own = if speed < STILL_VEL { Vec3::ZERO } else { vel };
    let raw = own + err * TRACK_GAIN * ramp(STILL_GAP, CATCH_GAP, gap);
    let raw = if flat { raw.with_y(0.0) } else { raw };
    raw.clamp_length_max((2.0 * top).max(1.5 * speed).max(CATCH_MIN))
}
