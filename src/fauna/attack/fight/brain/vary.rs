//! Delays and feints. A delayed attack holds at the peak of its wind-up for a share of it before it
//! strikes, so a player who rolls on the tell rolls too soon; a feint holds and never strikes, and a
//! real attack follows at once. The odds come from the level of the "Combat" setting, rise once the
//! player dodged early twice and while the animal is enraged, and never two holds come in a row. The
//! draw itself is made from the key of the animal and the universe second the attack starts in, so
//! every machine that starts the same attack draws the same hold. An attack that is not delayed still
//! takes a short breath at its peak ([`breath`]), so no two blows of an animal come on one beat.

use super::super::tune::Dial;
use super::tune::{BREATH, EARLY, EARLY_TWICE, HOLD, HOLD_MOST, RAGE_DELAY, TICKS};
use crate::universe::hash::{Rng, child};

/// Salt of the draws of the delays.
const VARY_KEY: u64 = 0x4445_4C41;

/// Salt of the draws of the breaths.
const BREATH_KEY: u64 = 0x4252_4541;

/// Returns the odds from 0 to 1 that the next attack holds, at `dial`, after `early` early dodges of
/// the player, `angry` or not, the last attack `held` or not. A level with no delays never holds.
pub fn odds(dial: &Dial, (early, angry): (u8, bool), held: bool) -> f32 {
    if dial.delay <= 0.0 || held {
        return 0.0;
    }
    let read = if early >= EARLY_TWICE { EARLY } else { 0.0 };
    let rage = if angry { RAGE_DELAY } else { 0.0 };
    (dial.delay + read + rage).min(HOLD_MOST)
}

/// Returns the seconds the attack of the animal `key` that starts at universe second `started` holds
/// at its peak, its wind-up `wind` seconds long, and whether it is a feint: it holds with odds
/// `chance`, for [`HOLD`] of its wind-up, and a held attack feints with odds `feint`.
pub fn vary(key: (u64, u8), started: f64, (chance, feint): (f32, f32), wind: f32) -> (f32, bool) {
    let beat = (started.max(0.0) * TICKS).floor() as u64;
    let mut rng = Rng::new(child(child(key.0 ^ VARY_KEY, u64::from(key.1)), beat));
    let (holds, share, feints) = (rng.unit() as f32, rng.unit() as f32, rng.unit() as f32);
    if holds >= chance {
        return (0.0, false);
    }
    let hold = wind.max(0.0) * (HOLD.0 + (HOLD.1 - HOLD.0) * share);
    (hold, feints < feint)
}

/// Returns the seconds the attack of the animal `key` that starts at universe second `started` waits
/// at its peak when it is not delayed, its wind-up `wind` seconds long: up to [`BREATH`] of it, drawn
/// alike on every machine.
pub fn breath(key: (u64, u8), started: f64, wind: f32) -> f32 {
    let beat = (started.max(0.0) * TICKS).floor() as u64;
    let mut rng = Rng::new(child(child(key.0 ^ BREATH_KEY, u64::from(key.1)), beat));
    wind.max(0.0) * BREATH * rng.unit() as f32
}
