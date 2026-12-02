//! What the game side decides of an impact before it crosses: which recipe a blow takes, how big
//! and how loud the bodies are, how far it carries, and which variant plays next.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::strike::{Strike, VARIANTS};
use super::tune::{BLOW_JOULES, BLOW_REACH, LOUD_KG, PERSON_KG, SIZES};
use crate::audio::hit::loudness;
use crate::audio::spatial::tune::{HIT, TOUCH};
use crate::audio::spatial::{Listener, Origin};
use crate::combat::{Blow, Weight};

/// Returns the recipe of a blow of `blow`.
pub fn kind_of(blow: &Blow) -> Kind {
    match blow {
        Blow::Slash => Kind::Slash,
        Blow::Pierce => Kind::Pierce,
        Blow::Blunt => Kind::Blunt,
        Blow::Shot => Kind::Bullet,
        Blow::Blast => Kind::Blast,
        Blow::Bite => Kind::Bite,
        Blow::Claw => Kind::Claw,
        Blow::Spit => Kind::Splat,
    }
}

/// Returns the heft of a blow of `weight`: 0 light, 1 heavy, 2 crushing.
pub fn heft_of(weight: &Weight) -> u8 {
    match weight {
        Weight::Light => 0,
        Weight::Heavy => 1,
        Weight::Crushing => 2,
    }
}

/// Returns the size of a body of `kg` against a person: the cube root of the mass ratio, its length.
pub fn size(kg: f32) -> f32 {
    (kg.max(0.0) / PERSON_KG).cbrt().clamp(SIZES.0, SIZES.1)
}

/// Returns how loud, 0 to 1, a body of `kg` makes its footfalls and stomps: on the logarithm of the
/// mass, full at [`LOUD_KG`].
pub fn loud(kg: f32) -> f32 {
    ((kg.max(1.0) / PERSON_KG).log10() / (LOUD_KG / PERSON_KG).log10()).clamp(0.2, 1.0)
}

/// Returns the reach of a blow of `joules`: one metre at [`BLOW_JOULES`], growing as the square root
/// of the energy, as the pressure of a source does.
pub fn reach(joules: f32) -> f32 {
    (joules.max(0.0) / BLOW_JOULES)
        .sqrt()
        .clamp(BLOW_REACH.0, BLOW_REACH.1)
}

/// Returns where a sound of `reach` at `at` starts for `listener`: held when it lands on the
/// listener's body or what it holds, which then carries it to the ears as much as the air is thin.
pub fn origin(listener: &Listener, at: Vec3, reach: f32) -> Origin {
    let touches = listener.body.is_some_and(|body| body.distance(at) <= TOUCH);
    match touches {
        true => Origin::Held(at, reach, HIT.1 * (1.0 - listener.air.density.min(1.0))),
        false => Origin::At(at, reach),
    }
}

/// Returns the strike of a blow of `blow` and `weight` with `joules` on `matter`.
pub fn blow(blow: &Blow, weight: &Weight, joules: f32, matter: Matter) -> Strike {
    Strike {
        heft: heft_of(weight),
        ..Strike::of(kind_of(blow), matter, loudness(joules))
    }
}

/// The variant each recipe played last, so the next play of it moves on: a repeat is never the
/// same sound twice in a row.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct Rotor {
    /// Plays of each recipe so far, in the order of [`Kind::ALL`].
    plays: [u8; 27],
}

impl Rotor {
    /// Returns `strike` with the next variant of its recipe.
    pub fn turn(&mut self, strike: Strike) -> Strike {
        let plays = &mut self.plays[strike.kind as usize];
        *plays = plays.wrapping_add(1);
        Strike {
            variant: *plays % VARIANTS,
            ..strike
        }
    }
}
