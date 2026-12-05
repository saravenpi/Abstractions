//! Moves that hold nothing on the pointer: a click with Shift sends an item straight across,
//! between the hotbar and the pack and onto or off the doll and the back where it fits, and a
//! number key sends the item under the pointer to that slot of the hotbar. Letting go of what
//! the pointer holds is here too.

use bevy::prelude::*;

use super::bench::Bench;
use super::deeds::Deed;
use super::drag::{Over, Spot};
use super::hold::HOLDING;
use crate::craft::pack::SlotEntry;

/// What the note line says when the other side has no free slot.
pub const FULL: &str = "No free slot on the other side.";

impl Deed<'_> {
    /// Returns whether Shift is held.
    pub(super) fn shifted(&self) -> bool {
        self.keys
            .any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    }

    /// Sends the chosen slot across, as a click with Shift does.
    pub(super) fn send_chosen(&mut self) {
        if let Some(at) = self.chosen_slot() {
            self.bench.held = None;
            self.send(Spot::Pack(at));
        }
    }

    /// Sends what lies in `at` across: from a slot of the pack as [`Deed::send_slot`] does, worn
    /// armor and the worn backpack back into the pack.
    pub(super) fn send(&mut self, at: Spot) {
        match at {
            Spot::Pack(at) => self.send_slot(at),
            Spot::Armor(slot) => self.unequip(slot),
            Spot::Back => self.take_off_backpack(),
            Spot::Chest(_) => {}
        }
    }

    /// Sends slot `at` of the pack across: armor onto the doll slot it is made for, a backpack
    /// onto the back, anything else between the hotbar and the pack.
    fn send_slot(&mut self, at: usize) {
        let armor = match self.pack.grid.get(at).copied().flatten() {
            Some(SlotEntry::Armor(id)) => self.pack.armor(id).map(|armor| armor.slot),
            _ => None,
        };
        if let Some(slot) = armor {
            self.fit(Spot::Pack(at), Spot::Armor(slot));
        } else if self.pack.backpack_at(at).is_some() {
            self.wear_backpack(at);
        } else if !self.pack.quick_move(at) && self.units(Spot::Pack(at)) > 0 {
            self.bench.note = FULL.to_string();
        }
    }

    /// Sends the item of the slot under the pointer, or of the chosen slot when the pointer is
    /// over no cell, to hotbar slot `slot`, trading places with what is there. Returns whether
    /// there was an item to send.
    pub(super) fn send_to_bar(&mut self, slot: usize) -> bool {
        let over = self.over.as_ref().and_then(|over| over.0);
        let from = match over {
            Some(Spot::Pack(at)) => Some(at),
            Some(_) => None,
            None => self.bench.selected_slot,
        };
        let Some(from) = from.filter(|at| self.units(Spot::Pack(*at)) > 0) else {
            return false;
        };
        self.bench.held = None;
        self.pack.swap_slots(from, slot);
        self.bench.selected_slot = Some(slot);
        true
    }
}

/// Lets go of what the pointer holds on Escape, or on a press of a mouse button away from every
/// cell: the item never left its slot, so it is simply back.
pub(super) fn let_go(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    over: Res<Over>,
    bench: ResMut<Bench>,
) {
    let away =
        over.0.is_none() && buttons.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    if bench.held.is_some() && (away || keys.just_pressed(KeyCode::Escape)) {
        forget(bench);
    }
}

/// Lets go of what the pointer holds, as when the screen closes, and clears the note line that
/// said how to put it down.
pub(super) fn forget(mut bench: ResMut<Bench>) {
    bench.held = None;
    if bench.note == HOLDING {
        bench.note.clear();
    }
}
