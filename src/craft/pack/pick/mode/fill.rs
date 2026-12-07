//! What a fill costs: a level dig that raises the ground takes basalt from the pack, the mass of the
//! volume it fills, about three tonnes for each cubic metre, and is refused with the reason when the
//! pack holds too little. The pack carries no soil, and basalt is the stone every dig gives where no
//! vein runs, so it is the one stone a fill takes: no ore and no crystal ever goes into the ground
//! unasked.

use super::super::limit::fill_refusal;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::vox::tune::CELL;

/// The stone a fill takes.
pub const FILLER: Stuff = Stuff::Mineral(Mineral::Basalt);

/// Returns the kilograms of basalt a fill of `filled` lattice cells takes: their volume at the
/// density of basalt.
pub fn mass(filled: u32) -> f32 {
    filled as f32 * CELL.powi(3) * Mineral::Basalt.material().density
}

/// Returns the kilograms of basalt `pack` holds.
pub fn held(pack: &Pack) -> f32 {
    pack.count_of(&FILLER) as f32 * FILLER.unit_mass()
}

/// Returns why `pack` cannot give the `kilograms` of basalt a fill takes, or nothing when it can.
pub fn lacking(pack: &Pack, kilograms: f32) -> Option<String> {
    let have = held(pack);
    (have + 1.0e-3 < kilograms).then(|| fill_refusal(kilograms, have))
}

/// Takes the `kilograms` of basalt a fill costs out of `pack` and returns true, or takes nothing
/// and returns false when the pack holds too little.
pub fn pay(pack: &mut Pack, kilograms: f32) -> bool {
    lacking(pack, kilograms).is_none() && pack.take(&FILLER, kilograms)
}
