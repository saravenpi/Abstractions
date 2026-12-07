//! What a blasting charge breaks: the rock its powder lifts by the powder factor of the stone, the
//! hole that shows it, the heaps it throws and how far its blast hurts.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::tune::{
    ANFO_JOULES, HEAPS, HURT_Z, POWDER_FACTOR, POWDER_RE, SOIL_FACTOR, TNT_JOULES, UNDER,
};
use crate::audio::Outer;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::pack::pick::bite::{rubble, rubble_mass};
use crate::craft::pack::pick::tune::COMPRESSIVE_PER_TENSILE;

/// Returns the kilograms of ANFO that hold the energy of `kilograms` of powder.
pub fn anfo(kilograms: f32) -> f32 {
    kilograms * POWDER_RE * TNT_JOULES / ANFO_JOULES
}

/// Returns the powder factor of the ground a charge lies on where it meets `outer` over `stone`, in
/// kilograms of ANFO per cubic metre: [`SOIL_FACTOR`] for soil, else a line in the compressive
/// strength of the stone, see [`POWDER_FACTOR`].
pub fn powder_factor(outer: Outer, stone: Mineral) -> f32 {
    if outer == Outer::Soil {
        return SOIL_FACTOR;
    }
    let compressive = stone.material().strength * COMPRESSIVE_PER_TENSILE;
    POWDER_FACTOR.0 + POWDER_FACTOR.1 * compressive
}

/// Returns the cubic metres of ground `kilograms` of powder break where they meet `outer` over
/// `stone`.
pub fn broken(kilograms: f32, (outer, stone): (Outer, Mineral)) -> f32 {
    anfo(kilograms) / powder_factor(outer, stone)
}

/// Returns the radius of the sphere that carves `volume` cubic metres out from under a face, in
/// metres, its centre half the radius under the face: see [`UNDER`].
pub fn bore(volume: f32) -> f32 {
    (3.0 * volume / (4.0 * PI * UNDER)).cbrt()
}

/// Returns how far from it the blast of `kilograms` of powder hurts, in metres: [`HURT_Z`] times
/// the cube root of the kilograms of TNT it holds.
pub fn hurt(kilograms: f32) -> f32 {
    HURT_Z * (kilograms * POWDER_RE).cbrt()
}

/// Returns the heaps the rubble of `volume` cubic metres broken out of `outer` over `stone` falls
/// in, around a hole of `radius` metres at `at`, in render space, on ground facing `up`: the mass of
/// the rock, in [`HEAPS`] heaps of a share each.
pub fn heaps(
    (at, up): (Vec3, Vec3),
    radius: f32,
    (volume, outer, stone): (f32, Outer, Mineral),
) -> [Spill; HEAPS] {
    let each = rubble_mass(volume, (outer, stone)) / HEAPS as f32;
    let (u, v) = up.any_orthonormal_pair();
    std::array::from_fn(|k| {
        let turn = k as f32 * TAU / HEAPS as f32;
        Spill {
            at: at + (u * turn.cos() + v * turn.sin()) * radius * 1.5,
            stack: rubble(stone, each),
        }
    })
}
