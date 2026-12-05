//! Health: how much damage an animal takes before it dies, from its mass, less per kilogram for the
//! largest animal of a planet, and the limp of a wounded one.

use super::tune::{GIANT, HEALTH, LIMP, WOUNDED};
use crate::life::Species;

/// The health of one animal, in joules of damage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Health {
    /// Health when unhurt.
    pub max: f32,
    /// Health left.
    pub now: f32,
}

impl Health {
    /// Returns the full health of an animal of `mass` kilograms: [`HEALTH`] joules per kilogram to
    /// the power 0.75.
    pub fn of(mass: f32) -> Self {
        let max = HEALTH * mass.max(0.01).powf(0.75);
        Self { max, now: max }
    }

    /// Returns the full health of the largest animal of a planet, of `mass` kilograms: [`GIANT`]
    /// joules per kilogram to the power 0.5.
    pub fn giant(mass: f32) -> Self {
        let max = GIANT * mass.max(0.01).sqrt();
        Self { max, now: max }
    }

    /// Returns the full health of an animal of `species`: [`Health::giant`] for the largest animal
    /// of its planet, [`Health::of`] for every other.
    pub fn of_species(species: &Species) -> Self {
        if species.boss {
            Self::giant(species.history.mass)
        } else {
            Self::of(species.history.mass)
        }
    }

    /// Returns the share of health left, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.now / self.max.max(1e-6)).clamp(0.0, 1.0)
    }

    /// Returns true when under [`WOUNDED`] of its health is left.
    pub fn wounded(&self) -> bool {
        self.share() < WOUNDED
    }

    /// Returns the share of its speed the animal goes at: [`LIMP`] when wounded.
    pub fn pace(&self) -> f32 {
        if self.wounded() { LIMP } else { 1.0 }
    }

    /// Takes `joules` of damage and returns true when it kills. The caller records the death in the
    /// kill ledger, `crate::life::herd::Ledger`.
    pub fn hurt(&mut self, joules: f32) -> bool {
        self.now = (self.now - joules.max(0.0)).max(0.0);
        self.now <= 0.0
    }
}
