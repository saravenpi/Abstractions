//! Which variant of a recipe plays next, so that a repeat never sounds stamped.

use bevy::prelude::*;

use super::kind::Kind;
use super::strike::{Strike, VARIANTS};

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
}
