//! The trigger: when a held gun fires and with how much power. A plain trigger fires while it is
//! held, as fast as the gun cycles; a burst gun fires a set of rounds per pull; a bow or a charge
//! beam builds power while held and fires on release, nothing if released too early. Each round
//! leaves within a cone that the sights close.

use bevy::prelude::*;

use super::tune::{LEAST_DRAW, PELLET_AIM, WEAK_DRAW};
use super::{GunState, GunStats};
use crate::condition::luck;

/// The trigger finger and the gun under it, this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Finger {
    /// The trigger is held.
    pub down: bool,
    /// The trigger was pulled this frame.
    pub pulled: bool,
    /// The gun has a round in it and is not reloading.
    pub ready: bool,
}

/// Returns the power of a round released after holding the trigger `held` seconds of a full
/// charge of `full` seconds: nothing under [`LEAST_DRAW`], then [`WEAK_DRAW`] rising to 1.
pub fn power(held: f32, full: f32) -> Option<f32> {
    let share = (held / full.max(f32::EPSILON)).clamp(0.0, 1.0);
    let rise = (share - LEAST_DRAW) / (1.0 - LEAST_DRAW);
    (share >= LEAST_DRAW).then_some(WEAK_DRAW + (1.0 - WEAK_DRAW) * rise)
}

/// Builds the charge while the trigger is held on a ready gun and returns the power of the round
/// when it is let go.
fn charged(state: &mut GunState, stats: &GunStats, finger: Finger, dt: f32) -> Option<f32> {
    if finger.down && finger.ready && state.cooldown <= 0.0 {
        state.charge = (state.charge + dt).min(stats.charge);
        return None;
    }
    let held = std::mem::take(&mut state.charge);
    (!finger.down && held > 0.0)
        .then(|| power(held, stats.charge))
        .flatten()
}

/// Returns the power of the round the gun of `stats` fires this frame under `finger`, or nothing,
/// advancing the charge or the burst in `state` over `dt` seconds.
pub fn pull(state: &mut GunState, stats: &GunStats, finger: Finger, dt: f32) -> Option<f32> {
    if stats.charge > 0.0 {
        return charged(state, stats, finger, dt);
    }
    if stats.burst > 1 {
        if finger.pulled && finger.ready && state.burst == 0 && state.cooldown <= 0.0 {
            state.burst = stats.burst;
        }
        return (state.burst > 0).then_some(1.0);
    }
    finger.down.then_some(1.0)
}

/// Returns the half-angle of the cone a round of `stats` leaves in, in radians: the hip-fire cone
/// closing as the sights come up (a spread of pellets only to [`PELLET_AIM`]), widened by wear.
pub fn cone(stats: &GunStats, ads: f32, wear: f32) -> f32 {
    let aim = if stats.pellets > 1 { PELLET_AIM } else { 1.0 };
    stats.spread * (1.0 - ads.clamp(0.0, 1.0) * aim) + wear.clamp(0.0, 1.0) * 0.015
}

/// Turns `fwd` by a deterministic offset of `seed` within `cone` radians.
pub fn spread_dir(fwd: Vec3, cone: f32, seed: u32) -> Vec3 {
    if cone <= 1.0e-5 {
        return fwd.normalize_or(Vec3::NEG_Z);
    }
    let (u, v) = fwd.any_orthonormal_pair();
    let dx = luck(seed ^ 0x51a7) * 2.0 - 1.0;
    let dy = luck(seed ^ 0xa3c9) * 2.0 - 1.0;
    (fwd + (u * dx + v * dy) * cone).normalize_or(Vec3::NEG_Z)
}
