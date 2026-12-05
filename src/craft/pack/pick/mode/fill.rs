//! What a fill costs: a level dig that raises the ground takes basalt from the pack, by the volume
//! it fills, and is refused with the reason when the pack holds too little. The pack carries no
//! soil, and basalt is the stone every dig gives where no vein runs, so it is the one stone a fill
//! takes: no ore and no crystal ever goes into the ground unasked.

use super::super::limit::fill_refusal;
use super::tune::FILL_PER_M3;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::vox::tune::CELL;

/// The stone a fill takes.
pub const FILLER: Stuff = Stuff::Mineral(Mineral::Basalt);

/// Returns the units of stone a fill of `filled` lattice cells takes: none for none, else one at
/// least.
pub fn units(filled: u32) -> u16 {
    let volume = filled as f32 * CELL.powi(3);
    (volume * FILL_PER_M3).ceil() as u16
}

/// Returns why `pack` cannot give the `units` of basalt a fill takes, or nothing when it can.
pub fn lacking(pack: &Pack, units: u16) -> Option<String> {
    let held = pack.count_of(&FILLER);
    (held < u32::from(units)).then(|| fill_refusal(units, held))
}

/// Takes the `units` of basalt a fill costs out of `pack` and returns true, or takes nothing and
/// returns false when the pack holds too little.
pub fn pay(pack: &mut Pack, units: u16) -> bool {
    pack.take_count(&FILLER, units)
}
