//! The one pattern of a species, drawn in the body frame at rest with its scale set by the body length,
//! so it flows across the joints instead of starting again on every part.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::super::math::{ease, noise};
use super::tune::{PATCH, REPEATS};

/// The pattern a species wears over its whole body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Motif {
    /// One colour with faint cloudy patches.
    Plain,
    /// Wavy stripes across the body axis that ring the legs.
    Stripes,
    /// Broad, sharp rings around the body, the warning pattern.
    Bands,
    /// Round spots.
    Spots,
    /// Rings of dark around a tinted middle, as on a big cat.
    Rosettes,
    /// Bands across the back that fade down the flanks.
    Saddles,
    /// Large soft blotches.
    Blotches,
}

/// Returns the share of the mark colour at `q`, the body frame position in body lengths, where the
/// surface faces `lift` up, for `motif` seeded by `seed`. Mirror sides match, except for spots.
pub fn share(motif: Motif, seed: u64, q: Vec3, lift: f32) -> f32 {
    let even = Vec3::new(q.x.abs(), q.y, q.z);
    let wobble = noise(seed ^ 0x3B, even * 3.0) - 0.5;
    match motif {
        Motif::Plain => PATCH * ease((noise(seed ^ 0xF07, even * 3.0) - 0.6) / 0.15),
        Motif::Stripes => {
            let wave = wave((q.z + 0.6 * q.y) * REPEATS[0] + 0.8 * wobble);
            ease((wave - 0.55) / 0.15)
        }
        Motif::Bands => ease((wave((q.z + 0.1 * q.y) * REPEATS[1]) - 0.45) / 0.08),
        Motif::Spots => ease((noise(seed ^ 0x5207, q * REPEATS[2]) - 0.62) / 0.06),
        Motif::Rosettes => rosette(noise(seed ^ 0x2053, q * REPEATS[3])),
        Motif::Saddles => {
            let wave = wave(q.z * REPEATS[4] + 0.6 * wobble);
            ease((wave - 0.5) / 0.15) * ease(lift / 0.5)
        }
        Motif::Blotches => 0.7 * ease((noise(seed ^ 0xB10, even * REPEATS[5]) - 0.55) / 0.12),
    }
}

/// Returns a smooth wave from 0 to 1 that repeats once per unit of `s`.
fn wave(s: f32) -> f32 {
    0.5 + 0.5 * (TAU * s).sin()
}

/// Returns the share of the mark colour of a rosette at the noise value `n`: full on a thin ring, a
/// third in the middle it closes.
fn rosette(n: f32) -> f32 {
    let ring = 1.0 - ease(((n - 0.6).abs() - 0.025) / 0.025);
    ring.max(0.35 * ease((n - 0.63) / 0.03))
}
