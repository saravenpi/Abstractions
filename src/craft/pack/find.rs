//! Looking up what the pack holds: a tool, a firearm or an armour piece by its id, what the
//! selected hotbar slot holds, and whether that takes the right mouse button.

use super::{Item, Pack, SlotEntry};
use crate::craft::armor::Armor;
use crate::craft::gun::Gun;
use crate::craft::matter::{Device, Stuff};

impl Pack {
    /// Returns the tool with `id`.
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    /// Returns the firearm with `id`.
    pub fn gun(&self, id: u32) -> Option<&Gun> {
        self.guns.iter().find(|gun| gun.id == id)
    }

    /// Returns the armor piece with `id`.
    pub fn armor(&self, id: u32) -> Option<&Armor> {
        self.armors.iter().find(|armor| armor.id == id)
    }

    /// Returns a mutable reference to the firearm with `id`.
    pub fn gun_mut(&mut self, id: u32) -> Option<&mut Gun> {
        self.guns.iter_mut().find(|gun| gun.id == id)
    }

    /// Returns the entry currently selected in the hotbar (`0..6`).
    pub fn held_entry(&self) -> Option<&SlotEntry> {
        self.grid.get(self.bar.held).and_then(|s| s.as_ref())
    }

    /// Returns the held tool, if the selected hotbar slot holds a crafted tool.
    pub fn held(&self) -> Option<&Item> {
        match self.held_entry()? {
            SlotEntry::Tool(id) => self.item(*id),
            _ => None,
        }
    }

    /// Returns the held firearm, if the selected hotbar slot holds a gun.
    pub fn held_gun(&self) -> Option<&Gun> {
        match self.held_entry()? {
            SlotEntry::Gun(id) => self.gun(*id),
            _ => None,
        }
    }

    /// Returns true when what the hand holds takes the right mouse button: a gun aims with it, a
    /// tool strikes with it while `drawn`, a chest, torch or workbench is placed with it, and a
    /// flashlight is switched with it. A tool slung on the back, stones, food and armour leave it
    /// free.
    pub fn held_takes_right(&self, drawn: bool) -> bool {
        match self.held_entry() {
            Some(SlotEntry::Gun(_)) => true,
            Some(SlotEntry::Tool(_)) => drawn,
            Some(SlotEntry::Stack { stuff, .. }) => {
                matches!(
                    stuff,
                    Stuff::Placeable(_) | Stuff::Device(Device::Flashlight)
                )
            }
            _ => false,
        }
    }
}
