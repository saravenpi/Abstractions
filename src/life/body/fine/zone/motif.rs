//! The one pattern of a species, drawn in the body frame at rest with its scale set by the body length,
//! so it flows across the joints instead of starting again on every part.
//!
//! It follows Murray's rules (Scientific American, 1988,
//! https://www.math.ttu.edu/~anpeace/files/Math5354Papers/murray_SciAm.pdf): a thin tapering part, the
//! tail and the lower legs, carries rings, so a spotted body may wear a ringed tail and never the
//! reverse; and a body too small or too large for the pattern to form is plain.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::super::math::{ease, lerp, noise};
use super::Spot;
use super::genes::Genes;
use super::region::Bone;
use super::tune::{
    BLOTCH, FEW_REPEATS, LEAST_WAVE, PATCH, PLAIN_HEAVY, PLAIN_LIGHT, REPEATS, RING_IN, RINGS_LEAST,
};
use crate::life::body::PartKind;

/// The pattern a species wears over its whole body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Motif {
    /// One colour with faint cloudy patches.
    Plain,
    /// Wavy stripes across the body axis that ring the legs.
    Stripes,
    /// Broad rings around the body, the warning pattern.
    Bands,
    /// Round spots.
    Spots,
    /// Rings of dark around a tinted middle, as on a big cat.
    Rosettes,
    /// Bands across the back that fade down the flanks.
    Saddles,
    /// Large soft blotches on the back and the upper flanks.
    Blotches,
}

impl Motif {
    /// Returns the metres of one repeat of this pattern on a body `length` metres long: a share of
    /// the length, never under [`LEAST_WAVE`], so a mark stays wide enough to read.
    pub fn grain(self, length: f32) -> f32 {
        (length / REPEATS[self as usize]).max(LEAST_WAVE)
    }

    /// Returns this pattern on an animal of `mass` kilograms and `length` metres: plain when it is
    /// lighter than [`PLAIN_LIGHT`], heavier than [`PLAIN_HEAVY`], or too short for a few repeats.
    pub fn sized(self, mass: f32, length: f32) -> Self {
        let small = length < FEW_REPEATS * self.grain(length);
        match small || !(PLAIN_LIGHT..=PLAIN_HEAVY).contains(&mass) {
            true => Motif::Plain,
            false => self,
        }
    }
}

/// Returns the share of the mark colour at `p`, the body frame position in repeats of the pattern,
/// where the surface faces `lift` up, for `motif` seeded by `seed`. Mirror sides match, except for
/// spots.
fn share(motif: Motif, seed: u64, p: Vec3, lift: f32) -> f32 {
    let even = Vec3::new(p.x.abs(), p.y, p.z);
    let wobble = noise(seed ^ 0x3B, even * 0.35) - 0.5;
    match motif {
        Motif::Plain => PATCH * ease((noise(seed ^ 0xF07, even) - 0.6) / 0.15),
        Motif::Stripes => ease((wave(p.z + 0.6 * p.y + 0.8 * wobble) - 0.45) / 0.35),
        Motif::Bands => ease((wave(p.z + 0.1 * p.y) - 0.38) / 0.22),
        Motif::Spots => ease((noise(seed ^ 0x5207, p) - 0.58) / 0.12),
        Motif::Rosettes => rosette(noise(seed ^ 0x2053, p)),
        Motif::Saddles => ease((wave(p.z + 0.6 * wobble) - 0.4) / 0.35) * ease(lift / 0.5),
        Motif::Blotches => {
            let broad = noise(seed ^ 0xB10, even);
            let fine = noise(seed ^ 0xB11, even * 2.3 + Vec3::splat(0.37));
            let blot = ease((0.65 * broad + 0.35 * fine - 0.47) / 0.2);
            BLOTCH * blot * ease((lift + 0.2) / 0.6)
        }
    }
}

/// Returns the share of the mark colour at `spot` on `bone` of a species of `genes`: its pattern on
/// the trunk, turning into rings down a tail and a lower leg. A thin part too short for
/// [`RINGS_LEAST`] rings, or on a plain species, fades to the ground colour instead.
pub fn marked(genes: &Genes, bone: &Bone, spot: &Spot) -> f32 {
    let body = share(
        genes.motif,
        genes.seed,
        spot.at / genes.grain,
        spot.normal.y,
    );
    let Some((start, reach, long)) = thin(bone, spot) else {
        return body;
    };
    let rings = match genes.motif == Motif::Plain || long < RINGS_LEAST * genes.grain {
        true => 0.0,
        false => ring(reach / genes.grain),
    };
    lerp(body, rings, ease(start / RING_IN))
}

/// Returns, for `spot` on a thin tapering part, how far along it lies as a share of the whole thin
/// limb, how many metres it lies from its root, and the length of the limb in metres: a tail counts
/// all its links, a lower leg its own length. Nothing for any other part.
fn thin(bone: &Bone, spot: &Spot) -> Option<(f32, f32, f32)> {
    if let Some((at, links)) = bone.tail {
        let links = f32::from(links.max(1));
        let from = f32::from(at) + spot.along;
        return Some((from / links, from * bone.size.y, links * bone.size.y));
    }
    let lower = bone.kind == PartKind::Shin;
    lower.then_some((spot.along, spot.along * bone.size.y, bone.size.y))
}

/// Returns the share of the mark colour on a ring pattern `turns` repeats from the root of a thin
/// part: a band with soft edges once per repeat.
fn ring(turns: f32) -> f32 {
    ease((wave(turns) - 0.38) / 0.3)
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
