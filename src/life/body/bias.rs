//! The lineage of a planet: every animal of one world shares a mild bias in the length of its legs,
//! the length of its muzzle and its build, so the animals of a planet look related while each species
//! keeps proportions of its own. The bias follows from the seed of the planet alone, the value the
//! palette family of its hides is drawn from too (`fine::zone::family`).

use super::tune::{BUILD_BIAS, LEG_BIAS, SNOUT_BIAS};
use crate::universe::hash::child;

/// Child of the seed of a planet the leg length of its animals is drawn from.
const LEG_SALT: u64 = 0x1E65;

/// Child of the seed of a planet the muzzle length of its animals is drawn from.
const SNOUT_SALT: u64 = 0x5A0F;

/// Child of the seed of a planet the build of its animals is drawn from.
const BUILD_SALT: u64 = 0xB11D;

/// The factors every species of one planet multiplies its own proportions by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bias {
    /// Limb length over the plain one.
    pub leg: f32,
    /// Muzzle length over the plain one.
    pub snout: f32,
    /// Torso width and depth over the plain one.
    pub build: f32,
}

impl Bias {
    /// Returns the bias of the animals of the planet of seed `planet`.
    pub fn of(planet: u64) -> Self {
        Self {
            leg: swing(planet, LEG_SALT, LEG_BIAS),
            snout: swing(planet, SNOUT_SALT, SNOUT_BIAS),
            build: swing(planet, BUILD_SALT, BUILD_BIAS),
        }
    }
}

/// Returns a factor from `1 - spread` to `1 + spread` drawn for `salt` on the planet of seed `planet`.
fn swing(planet: u64, salt: u64, spread: f32) -> f32 {
    let roll = (child(planet, salt) >> 40) as f32 / (1u64 << 24) as f32;
    1.0 + spread * (2.0 * roll - 1.0)
}
