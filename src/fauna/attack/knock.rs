//! Knockback: how far a blow pushes the body it struck, by the speed its energy can give that body's
//! mass. The same blow throws a light animal back and barely moves a heavy one.

use super::tune::{FLINCH_PUSH, KNOCK_SHARE, KNOCK_TIME};

/// Returns the metres a blow of `joules` pushes a body of `mass` kilograms and `length` metres: the
/// speed [`KNOCK_SHARE`] of its energy gives that mass, run for [`KNOCK_TIME`], never past
/// [`FLINCH_PUSH`] body lengths so no part leaves its socket.
pub fn knock(joules: f32, mass: f32, length: f32) -> f32 {
    let speed = (2.0 * KNOCK_SHARE * joules.max(0.0) / mass.max(0.01)).sqrt();
    (speed * KNOCK_TIME).min(FLINCH_PUSH * length.max(0.0))
}
