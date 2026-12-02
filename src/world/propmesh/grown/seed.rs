//! The individuals of a look: the first one of a species and age, and the seed each draws its jitter from.

use super::{AGES, Look};
use crate::life::flora::Dials;

impl Look {
    /// Returns the look of the first individual of the species of `dials` at age `variant`.
    pub fn first(dials: Dials, variant: u8) -> Self {
        Self {
            dials,
            variant,
            kin: 0,
        }
    }

    /// Returns the seed of the jitter of the look, from its age, its individual, its architecture and its
    /// species: the first individual keeps the seed every look had before individuals.
    pub fn seed(&self) -> u32 {
        let arch = u32::from(self.dials.architecture);
        let rank = u32::from(self.dials.kind.rank);
        (u32::from(self.variant) + 1 + AGES as u32 * u32::from(self.kin)).wrapping_mul(0x9E37_79B9)
            ^ arch.wrapping_mul(0x85EB_CA6B)
            ^ (rank + 1).wrapping_mul(0xC2B2_AE35)
    }
}
