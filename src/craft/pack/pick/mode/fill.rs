//! What a fill costs: a level dig that raises the ground takes stone from the pack, by the volume it
//! fills, and is refused with the reason when the pack holds too little. The pack carries no soil,
//! so any stone or ore fills, the one the weakest pick breaks first: the common stone goes before
//! the ore worth keeping.

use std::cmp::Reverse;

use super::super::tier::mineral_tier;
use super::tune::FILL_PER_M3;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::world::vox::tune::CELL;

/// Returns the units of stone a fill of `filled` lattice cells takes: none for none, else one at
/// least.
pub fn units(filled: u32) -> u16 {
    let volume = filled as f32 * CELL.powi(3);
    (volume * FILL_PER_M3).ceil() as u16
}

/// Returns the stones `pack` carries with how many units of each, in the order a fill takes them:
/// the stone the weakest pick breaks first, and of two alike the larger heap.
fn carried(pack: &Pack) -> Vec<(Mineral, u32)> {
    let count = |mineral: Mineral| pack.count_of(&Stuff::Mineral(mineral));
    let stones = Mineral::ALL
        .into_iter()
        .map(|mineral| (mineral, count(mineral)));
    let mut held: Vec<(Mineral, u32)> = stones.filter(|(_, count)| *count > 0).collect();
    held.sort_by_key(|(mineral, count)| (mineral_tier(*mineral), Reverse(*count)));
    held
}

/// Returns why `pack` cannot give the `units` of stone a fill takes, or nothing when it can.
pub fn lacking(pack: &Pack, units: u16) -> Option<String> {
    let held: u32 = carried(pack).iter().map(|(_, count)| count).sum();
    match held {
        _ if held >= u32::from(units) => None,
        0 => Some(format!(
            "Nothing to fill with. Carry stone: this takes {units}."
        )),
        _ => Some(format!(
            "Not enough stone to fill: this takes {units}, the pack holds {held}."
        )),
    }
}

/// Takes the `units` of stone a fill costs out of `pack` and returns true, or takes nothing and
/// returns false when the pack holds too little.
pub fn pay(pack: &mut Pack, units: u16) -> bool {
    if lacking(pack, units).is_some() {
        return false;
    }
    let mut left = units;
    for (mineral, count) in carried(pack) {
        let take = left.min(count.min(u32::from(u16::MAX)) as u16);
        pack.take_count(&Stuff::Mineral(mineral), take);
        left -= take;
    }
    true
}
