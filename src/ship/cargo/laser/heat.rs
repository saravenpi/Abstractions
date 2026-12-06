//! The coolant loop the mining laser heats: what runs on the ship makes heat, the radiators shed
//! it, and the loop keeps the difference. Past [`TRIP`] the laser cuts out, and fires again once
//! the loop is back under [`RESUME`].

use super::tune::{COOLANT, RESUME, TRIP};

/// Returns the kelvin over its working temperature of a loop `warm` kelvin over it, after `dt`
/// seconds of `watts` more heat made than shed: it never cools below its working temperature,
/// where the radiators run cooler.
pub fn warmed(warm: f32, watts: f32, dt: f32) -> f32 {
    (warm + watts * dt / COOLANT).max(0.0)
}

/// Returns true while a laser that was `cut` out, or a loop `warm` kelvin over its working
/// temperature, keeps the laser from firing.
pub fn tripped(cut: bool, warm: f32) -> bool {
    warm >= TRIP || (cut && warm > RESUME)
}

/// Returns the seconds a loop `warm` kelvin over its working temperature takes to reach [`TRIP`]
/// at `watts` more heat made than shed; nothing when it does not warm.
pub fn left(warm: f32, watts: f32) -> Option<f32> {
    (watts > 0.0).then(|| (TRIP - warm).max(0.0) * COOLANT / watts)
}
