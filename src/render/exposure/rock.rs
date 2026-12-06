//! The eye under rock. The open sky is metered by [`super::target_ev`], whose night the owner keeps
//! dark by following only part of the fall of the light. Under rock the light that reaches the
//! camera is the share [`crate::render::Shelter`] of the sky, a real dimming the eye follows all
//! the way, stop for stop, until it is open as far as it goes, [`DARKEST_EV`]. So a cave with no
//! lamp is black, and a lamp, a torch or a flashlight lights it as it would to an adapted eye.

use super::tune::DARKEST_EV;

/// Returns the EV100 of the camera from the exposure `ev` metered for the open sky, with
/// `shelter` the share of the sky's light that reaches it: one stop more open for each halving of
/// the share, never past [`DARKEST_EV`], and never darker than the open sky.
pub fn sheltered(ev: f32, shelter: f32) -> f32 {
    let stops = shelter.clamp(0.0, 1.0).max(f32::MIN_POSITIVE).log2();
    (ev + stops).max(DARKEST_EV.min(ev))
}
