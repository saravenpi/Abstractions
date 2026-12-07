//! The power of the flashlight: whether it is lit, the charge of the cell inside it, and the cells
//! it takes from the pack as each one runs flat.

use bevy::prelude::*;

use super::tune::{FULL, POWER};
use crate::craft::matter::{CELL_JOULES, Device, Stuff};
use crate::craft::pack::{Pack, SlotEntry};

/// Joules one percent of the charge of a cell holds.
pub const PERCENT_JOULES: f32 = CELL_JOULES / FULL as f32;

/// Whether the flashlight in the robot's hand is lit.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Beam {
    /// True while it is lit.
    pub on: bool,
}

/// Returns true when the held hotbar slot of `pack` holds a flashlight.
pub fn held(pack: &Pack) -> bool {
    matches!(
        pack.held_entry(),
        Some(SlotEntry::Stack {
            stuff: Stuff::Device(Device::Flashlight),
            ..
        })
    )
}

/// Returns true when the flashlight of `pack` holds charge, after putting in a fresh cell from the
/// pack when the one inside is flat.
pub fn charged(pack: &mut Pack) -> bool {
    if pack.cell > 0 {
        return true;
    }
    if !pack.take_count(&Stuff::Device(Device::Cell), 1) {
        return false;
    }
    pack.cell = FULL;
    true
}

/// Returns whether the flashlight is lit after a press of its switch while it was `on`: a lit one
/// goes out, and a dark one lights when it is in the hand of `pack` and has charge.
pub fn switched(on: bool, pack: &mut Pack) -> bool {
    !on && held(pack) && charged(pack)
}

/// Takes from the cell of `pack` one percent for each [`PERCENT_JOULES`] of `spent`, the joules
/// drawn since the last percent, putting in a fresh cell as one runs flat. Returns false once no
/// cell is left with charge.
pub fn spend(spent: &mut f32, pack: &mut Pack) -> bool {
    while *spent >= PERCENT_JOULES {
        *spent -= PERCENT_JOULES;
        pack.cell = pack.cell.saturating_sub(1);
        if !charged(pack) {
            *spent = 0.0;
            return false;
        }
    }
    true
}

/// Returns the joules a lit flashlight draws in `dt` seconds.
pub fn drawn(dt: f32) -> f32 {
    POWER * dt.max(0.0)
}
