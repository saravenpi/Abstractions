//! Which archetype a species is drawn as: how often each skeletal archetype comes up, and which one a
//! body of another plan grows into when it is too heavy for that plan and is rebuilt on a skeleton.

use super::super::build::archetypes;
use super::COUNT;
use crate::life::Plan;
use crate::universe::hash::Rng;

/// Weight of each skeletal archetype in the draw, in archetype order. The plain grazer and the flyer
/// weigh two, so flyers keep about the share they had among eight archetypes, and the long-necked
/// titan browser weighs one in seventeen.
const ODDS: [u32; COUNT as usize] = [2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];

/// The skeletal archetype a too heavy body of each segmented archetype is rebuilt as: the crawler as
/// a crawler, the worm as a sprawling lizard, the hexapod as the hexapod stalker, the mantid as the
/// theropod and the arachnid as the eight-legged strider.
const SEGMENTED: [u8; 5] = [14, 8, 6, 5, 13];

/// The skeletal archetype a too heavy jelly is rebuilt as: the bell as the behemoth, the legged
/// jelly as the eight-legged strider.
const RADIAL: [u8; 2] = [7, 13];

/// The skeletal archetype a too heavy slime is rebuilt as: the brute or the shelled tortoise.
const AMORPHOUS: [u8; 2] = [10, 11];

/// The skeletal archetype a too heavy crystal body is rebuilt as: the shelled tortoise or the brute.
const CRYSTALLINE: [u8; 2] = [11, 10];

/// The skeletal archetype of a swarm, which is never rebuilt: the weasel or the deer.
const COLONIAL: [u8; 2] = [9, 12];

/// Returns an archetype of `plan` drawn with `rng`: a skeletal one by [`ODDS`], any other evenly.
pub fn pick(plan: Plan, rng: &mut Rng) -> u8 {
    if plan != Plan::Skeletal {
        return rng.below(u32::from(archetypes(plan))) as u8;
    }
    let mut roll = rng.below(ODDS.iter().sum());
    for (archetype, odd) in ODDS.into_iter().enumerate() {
        if roll < odd {
            return archetype as u8;
        }
        roll -= odd;
    }
    0
}

/// Returns the skeletal archetype a body of `form`, its plan and archetype, is rebuilt as on a
/// skeleton, so a heavy body keeps the build of its kind: a skeletal body keeps its own.
pub fn skeleton((plan, archetype): (Plan, u8)) -> u8 {
    let table: &[u8] = match plan {
        Plan::Skeletal => return archetype,
        Plan::Segmented => &SEGMENTED,
        Plan::Radial => &RADIAL,
        Plan::Amorphous => &AMORPHOUS,
        Plan::Crystalline => &CRYSTALLINE,
        Plan::Colonial => &COLONIAL,
    };
    table[usize::from(archetype) % table.len()]
}
