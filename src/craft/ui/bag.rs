//! The backpack on the pack screen: what its slot beside the figure shows, and the deeds that put
//! a backpack on and take it off. The pack decides what is allowed; a refusal goes to the note
//! line in the words of [`Kept`].

use super::deeds::Deed;
use super::drag::Spot;
use super::grid::{COLS, Face};
use super::models::ItemPreview;
use super::reason::capital;
use crate::craft::matter::Stuff;
use crate::craft::pack::{Kept, Pack};
use crate::ui::theme;

/// Returns what the backpack slot shows: the backpack worn with the slots it adds, or the name
/// of the slot. Its tooltip names the backpack worn, or says how to wear one.
pub fn back_face(pack: &Pack) -> Face {
    let Some(bag) = pack.backpack else {
        return Face {
            tag: Some("Back"),
            tip: "Backpack: put one here to wear it, Shift click to take it off".to_string(),
            ..Face::default()
        };
    };
    let slots = bag.rows() * COLS;
    Face {
        preview: Some(ItemPreview::from_stuff(&Stuff::Backpack(bag))),
        badge: Some((format!("+{slots}"), theme::ACCENT)),
        tip: format!("{}, +{slots} slots", capital(bag.name())),
        ..Face::default()
    }
}

impl Deed<'_> {
    /// Wears the backpack that lies in slot `from`, the one worn before going back into the pack,
    /// or says why it stays.
    pub fn wear_backpack(&mut self, from: usize) {
        self.bench.note = match self.pack.backpack_at(from) {
            Some(_) => Kept::note(self.pack.wear_backpack(from)),
            None => "That is not a backpack.".to_string(),
        };
        self.forget_gone();
    }

    /// Takes the worn backpack off into a free slot of the pack, or says why it stays on.
    pub fn take_off_backpack(&mut self) {
        self.bench.note = match self.pack.take_off_backpack() {
            Ok(bag) => format!("Took off the {}.", bag.name()),
            Err(kept) => kept.why().to_string(),
        };
        self.forget_gone();
    }

    /// Forgets the chosen slot and what the pointer holds when the pack no longer has them, as after a
    /// backpack with more rows came off.
    fn forget_gone(&mut self) {
        let room = self.pack.capacity();
        let kept = |slot: Option<usize>| slot.filter(|at| *at < room);
        self.bench.selected_slot = kept(self.bench.selected_slot);
        let held = self.bench.held;
        self.bench.held = held.filter(|held| match held.from {
            Spot::Pack(at) => at < room,
            _ => true,
        });
    }
}
