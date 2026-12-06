//! What a fill costs: a level dig that raises the ground takes basalt from the pack, as many units
//! as the volume it fills holds, and is refused with the reason when the pack holds too little. The pack carries no
//! soil, and basalt is the stone every dig gives where no vein runs, so it is the one stone a fill
//! takes: no ore and no crystal ever goes into the ground unasked.

use super::super::limit::fill_refusal;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff, UNIT_VOLUME};
use crate::world::vox::tune::CELL;

/// The stone a fill takes.
pub const FILLER: Stuff = Stuff::Mineral(Mineral::Basalt);

/// Returns the units of stone a fill of `filled` lattice cells takes: the units of basalt each cell
/// holds, 1,250 to a cell of an eighth of a cubic metre.
pub fn units(filled: u32) -> u32 {
    filled * (CELL.powi(3) / UNIT_VOLUME).round() as u32
}

/// Returns why `pack` cannot give the `units` of basalt a fill takes, or nothing when it can.
pub fn lacking(pack: &Pack, units: u32) -> Option<String> {
    let held = pack.count_of(&FILLER);
    (held < units).then(|| fill_refusal(units, held))
}

/// Takes the `units` of basalt a fill costs out of `pack` and returns true, or takes nothing and
/// returns false when the pack holds too little.
pub fn pay(pack: &mut Pack, units: u32) -> bool {
    u16::try_from(units).is_ok_and(|units| pack.take_count(&FILLER, units))
}
