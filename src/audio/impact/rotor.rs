//! Which variant or seed of a recipe plays next, so that a repeat never sounds stamped.

use bevy::prelude::*;

use super::kind::Kind;
use super::strike::{Strike, VARIANTS};

/// Step between the seeds of two plays of a recipe in a row: odd and far from 1, so two seeds in a
/// row never meet, even with their lowest bit set.
const SEED_STEP: u8 = 157;

/// The variant each recipe played last, so the next play of it moves on: a repeat is never the
/// same sound twice in a row.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Rotor {
    /// Plays of each recipe so far, in the order of [`Kind::ALL`].
    plays: [u8; Kind::ALL.len()],
}

impl Default for Rotor {
    /// Starts with no recipe played: the standard library derives no default past 32 entries.
    fn default() -> Self {
        Self {
            plays: [0; Kind::ALL.len()],
        }
    }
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

    /// Returns `strike` with a seed of its own: never 0, which plays the recipe as written, and
    /// never the seed its recipe took the play before. The variant stays as it is, so the seed
    /// alone moves the sound.
    pub fn seed(&mut self, strike: Strike) -> Strike {
        let plays = &mut self.plays[strike.kind as usize];
        *plays = plays.wrapping_add(1);
        Strike {
            seed: plays.wrapping_mul(SEED_STEP) | 1,
            ..strike
        }
    }
}
