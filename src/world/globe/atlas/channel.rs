//! Channels: what flows down a planet's high ground, how wide and deep its bed grows, and its cross profile.

use super::tune::{CUT, FLOOR, FLOOR_DRY, GORGE, REACH, SIDE};
use crate::universe::{PlanetClass, PlanetRecord, Water};
use crate::world::SEA_LEVEL;
use crate::world::islands::smooth;
use crate::world::surface::Surface;

/// Grid steps after which a channel has grown to its full width and depth.
const GROWN: f32 = 20.0;

/// What runs down the high ground of a planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flowing {
    /// Nothing: no channel is carved.
    Nothing,
    /// Rivers of water from the wet highlands, on worlds of liquid water seas.
    Water,
    /// Dark flows of molten rock from the high ground to the lava seas.
    Lava,
}

impl Flowing {
    /// Returns what flows on a planet of `record` that has a sea when `sea` is set.
    pub fn of(record: &PlanetRecord, sea: bool) -> Self {
        match (record.class, record.water) {
            _ if !sea => Flowing::Nothing,
            (PlanetClass::Ocean | PlanetClass::Island, Water::Liquid) => Flowing::Water,
            (PlanetClass::Lava, _) => Flowing::Lava,
            _ => Flowing::Nothing,
        }
    }

    /// Returns the half width and the depth in metres of a channel `step` grid steps from its source.
    ///
    /// Rivers grow from 6 to 24 m wide and 2 to 6 m deep, lava flows from 4 to 10 m wide and 1 to 2 m deep.
    pub fn size(self, step: usize) -> (f32, f32) {
        let grown = smooth(0.0, GROWN, step as f32);
        match self {
            Flowing::Lava => ((4.0 + 6.0 * grown) * 0.5, 1.0 + grown),
            _ => ((6.0 + 18.0 * grown) * 0.5, 2.0 + 4.0 * grown),
        }
    }

    /// Returns the surface of a channel bed.
    pub fn bed(self) -> Surface {
        match self {
            Flowing::Lava => Surface::Rock,
            _ => Surface::River,
        }
    }
}

/// Returns how much a channel of half width `half` pulls the ground towards its bed `distance` metres
/// from its middle: 1 across a flat bottom, falling smoothly to 0 at the top of its banks.
pub fn pull(distance: f32, half: f32) -> f32 {
    smooth(1.7 * half, 0.4 * half, distance)
}

/// Returns the ground `height` pressed into the valley of a channel of half width `half` whose water
/// stands `top` metres high, `distance` metres from its middle: a flat floor [`FLOOR`] half widths wide at
/// the height of the water, sides rising [`SIDE`] metres per metre, the cut fading to nothing at [`REACH`],
/// so the ground beyond is left as it is. The floor is cut as deep as it takes, so the bed never climbs
/// over a hill on the course; the sides are cut no deeper than [`CUT`] from [`GORGE`] floor widths out.
/// Ground under the valley is never raised.
pub fn valley(distance: f32, half: f32, (top, height): (f32, f32)) -> f32 {
    let floor = top.max(SEA_LEVEL + FLOOR_DRY);
    let wide = half * FLOOR;
    let side = floor + SIDE * (distance - wide).max(0.0);
    let over = (height - side).max(0.0);
    let gorge = over * smooth(wide * GORGE, wide, distance);
    let most = CUT * smooth(REACH, wide.min(REACH * 0.5), distance) + gorge;
    height - over.min(most)
}
