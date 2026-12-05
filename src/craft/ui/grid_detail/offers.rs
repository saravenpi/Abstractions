//! What can be done with the chosen slot, as buttons under its details: hold it, send it across,
//! wear it, dress its edge, put it down. The first button that works is the filled one, so the
//! likely action of each kind leads: Hold for a tool or a gun, Wear for armour and a backpack,
//! the move to the hotbar for anything else. The note of the last action stands under them.

use bevy::prelude::*;

use super::super::click::Press;
use super::chosen;
use crate::craft::matter::Stuff;
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::ui::{
    Icon, Offer, Role, filled_offer, notice_row, offers_row, spawn_offer, text, theme,
};

/// Returns a button that names `words` with `icon` and does `press`. It shows no key: the screen
/// keeps its key hints to the line at the bottom.
fn offer(press: Press, (icon, words): (Icon, &'static str)) -> (Press, Offer) {
    let offer = Offer {
        icon: Some(icon),
        words,
        key: None,
        enabled: true,
    };
    (press, offer)
}

/// Returns true when what lies in a slot is worn: armour or a backpack.
fn worn(entry: &SlotEntry) -> bool {
    match entry {
        SlotEntry::Armor(_) => true,
        SlotEntry::Stack { stuff, .. } => matches!(stuff, Stuff::Backpack(_)),
        _ => false,
    }
}

/// Returns the button that sends slot `at` holding `entry` across: Wear for what is worn, else
/// the move between the hotbar and the pack.
fn send(entry: &SlotEntry, at: usize) -> (Press, Offer) {
    let face = match (worn(entry), at < BAR_SLOTS) {
        (true, _) => (Icon::Shield, "Wear"),
        (false, true) => (Icon::Pack, "To pack"),
        (false, false) => (Icon::Arrow, "To hotbar"),
    };
    offer(Press::Send, face)
}

/// Returns the button that holds the chosen slot, which does nothing on the slot `held` already.
fn hold(held: bool) -> (Press, Offer) {
    let (press, offer) = offer(Press::Hold, (Icon::Check, "Hold"));
    (
        press,
        Offer {
            enabled: !held,
            ..offer
        },
    )
}

/// Returns the button that dresses the edge of a tool.
fn dress() -> (Press, Offer) {
    offer(Press::Dress, (Icon::Repair, "Dress"))
}

/// Returns the button that puts the stack down: one piece, or all of it when `whole`.
fn put_down(whole: bool) -> (Press, Offer) {
    match whole {
        true => offer(Press::DropAll, (Icon::Trash, "Drop all")),
        false => offer(Press::Drop, (Icon::Trash, "Drop")),
    }
}

/// Returns the buttons for slot `at` of `pack`, in order, the first that works filled, or none
/// while the slot holds nothing. Hold does nothing on the hotbar slot already held.
pub fn offers(pack: &Pack, at: Option<usize>) -> Vec<(Press, Offer)> {
    let Some((at, entry)) = chosen(pack, at) else {
        return Vec::new();
    };
    let hold = hold(at < BAR_SLOTS && at == pack.bar.held);
    let (send, drop) = (send(&entry, at), put_down(false));
    match entry {
        SlotEntry::Tool(_) => vec![hold, send, dress(), drop],
        SlotEntry::Gun(_) => vec![hold, send, drop],
        SlotEntry::Armor(_) => vec![send, drop],
        SlotEntry::Stack { count, .. } if count > 1 => vec![send, drop, put_down(true)],
        SlotEntry::Stack { .. } => vec![send, drop],
    }
}

/// Spawns the buttons for slot `at` of `pack` under `parent`, then `note`, what the last action
/// did, when there is one.
pub fn spawn_deeds(parent: &mut ChildSpawnerCommands, pack: &Pack, at: Option<usize>, note: &str) {
    let list = offers(pack, at);
    let shown: Vec<Offer> = list.iter().map(|(_, offer)| offer.clone()).collect();
    let filled = filled_offer(&shown);
    parent.spawn(offers_row()).with_children(|row| {
        for (index, (press, offer)) in list.iter().enumerate() {
            spawn_offer(row, offer, *press, filled == Some(index));
        }
    });
    if !note.is_empty() {
        let words = text(note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, words));
    }
}
