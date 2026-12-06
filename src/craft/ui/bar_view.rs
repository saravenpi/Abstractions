//! What the hotbar of the game shows, as a value it can compare: the picture and numbers of each
//! of its six slots, the held slot, whether its tool is drawn, and the rounds line of a held gun.
//! The hotbar draws its slots again only when this changes, so a pack touched with no change the
//! player can see never takes the pictures of the slots away.

use bevy::prelude::*;

use super::models::ItemPreview;
use super::rounds::{rounds_line, spare_line};
use crate::craft::build::Place;
use crate::craft::pack::{Pack, SLOTS, SlotEntry};

/// What one slot of the hotbar shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HudSlot {
    /// A tool or a piece of armour, and how worn it is from 0 to 1.
    Tool(ItemPreview, f32),
    /// A gun, the rounds loaded and how many it holds.
    Gun(ItemPreview, u8, u8),
    /// A stack and how many it holds.
    Stack(ItemPreview, u16),
}

/// What the hotbar shows. Kept on the hotbar node: what its slots were last drawn from.
#[derive(Component, Debug, Clone, PartialEq, Default)]
pub struct Shown {
    /// What each of the six slots shows, or nothing for an empty one.
    pub slots: Vec<Option<HudSlot>>,
    /// The held slot.
    pub held: usize,
    /// Whether the tool of the held slot is in the hands.
    pub drawn: bool,
    /// The words of the action of the held gun beside the slots, if any.
    pub rounds: Option<String>,
    /// The kind of round the held gun loads and how many the pack holds, if a gun is held, or the
    /// charge of the cell of a held flashlight.
    pub spare: Option<String>,
}

/// Returns what slot `at` of `pack` shows, its tools worn as they are at `place`.
pub fn resolve(pack: &Pack, at: usize, place: &Place) -> Option<HudSlot> {
    let entry = pack.grid.get(at)?.as_ref()?;
    let preview = ItemPreview::from_slot(pack, entry)?;
    Some(match *entry {
        SlotEntry::Tool(id) => HudSlot::Tool(preview, pack.item(id)?.worn(place).unwrap_or(0.0)),
        SlotEntry::Gun(id) => {
            let gun = pack.gun(id)?;
            HudSlot::Gun(preview, gun.loaded, gun.kind.stats().capacity)
        }
        SlotEntry::Armor(id) => HudSlot::Tool(preview, pack.armor(id)?.wear),
        SlotEntry::Stack { count, .. } => HudSlot::Stack(preview, count),
    })
}

impl Shown {
    /// Returns what the hotbar shows of `pack` used at `place`, with the held tool `drawn`.
    pub fn of(pack: &Pack, place: &Place, drawn: bool) -> Self {
        Self {
            slots: (0..SLOTS).map(|at| resolve(pack, at, place)).collect(),
            held: pack.bar.held,
            drawn,
            rounds: rounds_line(pack),
            spare: spare_line(pack),
        }
    }
}
