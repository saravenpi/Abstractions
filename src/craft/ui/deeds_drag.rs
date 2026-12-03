//! What a drop does on the pack screen: a drag is a pick up where the button went down and a put
//! down where it went up, as two clicks would be, the right button carrying half a stack. Armor
//! is worn by dropping it on its slot and taken off by dragging it back to the pack, and the
//! backpack goes on and off the same way, in `bag`. Every move is one the pack already knows:
//! nothing here decides what stacks or what fits.

use super::deeds::Deed;
use super::drag::Spot;
use crate::craft::armor::{Armor, ArmorSlot};
use crate::craft::pack::SlotEntry;

impl Deed<'_> {
    /// Drops what was dragged from `from` onto `to`, half of a stack when `half`: a pick up and a
    /// put down in one move, so a drag does what two clicks do. A drop the two spots do not allow
    /// changes nothing, and the pointer holds nothing after.
    pub fn drop_on(&mut self, from: Spot, to: Spot, half: bool) {
        self.bench.held = None;
        self.lift(from, half);
        if let Some(held) = self.bench.held {
            self.put(held, to, held.count);
        }
        self.bench.held = None;
    }

    /// Moves an item between the pack and what the robot wears: armor onto the doll and off it,
    /// the backpack onto the back and off it. A move the two spots do not allow changes nothing.
    pub(super) fn fit(&mut self, from: Spot, to: Spot) {
        match (from, to) {
            (Spot::Pack(from), Spot::Armor(slot)) => self.wear(from, slot),
            (Spot::Armor(slot), Spot::Pack(to)) => self.take_off(slot, to),
            (Spot::Pack(from), Spot::Back) => self.wear_backpack(from),
            (Spot::Back, Spot::Pack(_)) => self.take_off_backpack(),
            _ => {}
        }
    }

    /// Wears the armor of slot `from` when it is made for `slot`, and puts the piece worn there
    /// before back in its place.
    fn wear(&mut self, from: usize, slot: ArmorSlot) {
        let piece = match self.pack.grid.get(from).copied().flatten() {
            Some(SlotEntry::Armor(id)) => self.pack.armor(id).filter(|armor| armor.slot == slot),
            _ => None,
        };
        let name = piece.map(Armor::name);
        self.bench.note = match name {
            Some(name) if self.pack.equip_armor_from_slot(from) => format!("Equipped {name}."),
            _ => format!(
                "That is not armour for the {}.",
                slot.label().to_lowercase()
            ),
        };
    }

    /// Takes the armor worn in `slot` off into the empty slot `to`, or swaps it with a piece for
    /// the same body part that lies there.
    fn take_off(&mut self, slot: ArmorSlot, to: usize) {
        let Some((id, name)) = self.pack.equipped_armor(slot).map(|a| (a.id, a.name())) else {
            return;
        };
        let done = match self.pack.grid.get(to).copied() {
            Some(None) => self.pack.unequip_armor(slot) && self.settle(id, to),
            Some(Some(SlotEntry::Armor(other))) => {
                let fits = self.pack.armor(other).is_some_and(|a| a.slot == slot);
                fits && self.pack.equip_armor_from_slot(to)
            }
            _ => false,
        };
        self.bench.note = match done {
            true => format!("Unequipped {name}."),
            false => "That slot is taken: drop the armour on an empty one.".to_string(),
        };
    }

    /// Moves the armor `id` from the slot it was put down in to slot `to`.
    fn settle(&mut self, id: u32, to: usize) -> bool {
        let entry = Some(SlotEntry::Armor(id));
        let at = self.pack.grid.iter().position(|slot| *slot == entry);
        at.is_some_and(|at| at == to || self.pack.swap_slots(at, to))
    }
}
