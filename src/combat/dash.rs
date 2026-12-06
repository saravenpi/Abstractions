//! The dash of a dodge: how fast it carries the body and how far it has gone, at any age.
//!
//! The speed peaks on the first frame, with no wind-up, then eases out to [`DODGE_EXIT`] at
//! [`DODGE_TIME`]: `exit + (peak - exit) * (1 - s^2)` at the share `s` of the dash. A dash bursts
//! and slows as Celeste's does, from its top speed down (https://celesteclassic.github.io/glossary),
//! and never glides at one speed. The peak follows from [`DODGE_REACH`], so the dash covers exactly
//! that on flat ground.

use super::tune::{DODGE_EXIT, DODGE_REACH, DODGE_TIME};

/// Returns the top speed of a dash, on its first frame, in metres per second: 9.75 for a reach of
/// 4.5 m in 0.6 s handed over at 3 m/s.
pub fn peak() -> f32 {
    DODGE_EXIT + 1.5 * (DODGE_REACH / DODGE_TIME - DODGE_EXIT)
}

/// Returns the speed of a dash `age` seconds in, in metres per second: none before or after it.
pub fn speed(age: f32) -> f32 {
    let share = age / DODGE_TIME;
    match (0.0..1.0).contains(&share) {
        true => DODGE_EXIT + (peak() - DODGE_EXIT) * (1.0 - share * share),
        false => 0.0,
    }
}

/// Returns the metres a dash has covered on flat ground `age` seconds in: [`DODGE_REACH`] from its
/// end on.
pub fn covered(age: f32) -> f32 {
    let share = (age / DODGE_TIME).clamp(0.0, 1.0);
    let eased = share - share * share * share / 3.0;
    DODGE_TIME * (DODGE_EXIT * share + (peak() - DODGE_EXIT) * eased)
}
