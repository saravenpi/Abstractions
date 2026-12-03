//! Which archetype a species is drawn as: how often each skeletal archetype comes up, and which one a
//! body of another plan grows into when it is too heavy for that plan and is rebuilt on a skeleton.

use super::super::build::archetypes;
use super::COUNT;
use crate::life::Plan;
use crate::universe::hash::Rng;

/// The flyer: the archetype that grows wings where the air carries it.
const FLYER: u8 = 3;

/// Archetypes the draw chose among when there were eight. The flyer keeps the one in eight it had
/// then, so every species that flew still flies and every walker still walks: which species walk and
/// how heavy they are stay as they were, and only the build of a walker is drawn anew.
const FIRST: u64 = 8;

/// Weight of each skeletal archetype in the draw of those that do not fly, in archetype order: the
/// plain grazer weighs two, the long-necked titan browser one in fifteen, the flyer nothing.
const ODDS: [u32; COUNT as usize] = [2, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];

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

/// Returns an archetype of `plan` drawn with `rng`: any other plan's evenly, a skeletal one by the
/// draw among the first eight, the flyer where that draw gave it, else by [`ODDS`] from the rest of
/// the same number.
pub fn pick(plan: Plan, rng: &mut Rng) -> u8 {
    if plan != Plan::Skeletal {
        return rng.below(u32::from(archetypes(plan))) as u8;
    }
    let first = (rng.next() >> 32) * FIRST;
    if first >> 32 == u64::from(FLYER) {
        return FLYER;
    }
    let total = u64::from(ODDS.iter().sum::<u32>());
    weighed((((first & 0xFFFF_FFFF) * total) >> 32) as u32)
}

/// Returns the archetype that `roll`, below the sum of [`ODDS`], falls on.
fn weighed(mut roll: u32) -> u8 {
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
