//! Why a backpack stays where it is, in words for the player, and finding a backpack in a slot.

use super::Pack;
use super::slot::SlotEntry;
use crate::craft::matter::{Bag, Stuff};

/// Why a backpack was not put on or taken off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// There is no backpack to move: none is worn, or the slot holds none.
    Missing,
    /// The rows that would go still hold items.
    Loaded,
    /// No slot is free for the backpack that comes off.
    Full,
}

impl Kept {
    /// Returns the sentence that tells the player why, and what to do.
    pub fn why(self) -> &'static str {
        match self {
            Kept::Missing => "No backpack there.",
            Kept::Loaded => "Backpack rows hold items: empty them first.",
            Kept::Full => "Pack full: free a slot for the backpack.",
        }
    }

    /// Returns the note that tells the player how putting a backpack on went.
    pub fn note(worn: Result<Bag, Kept>) -> String {
        match worn {
            Ok(bag) => format!("Wearing the {}.", bag.name()),
            Err(kept) => kept.why().to_string(),
        }
    }
}

impl Pack {
    /// Returns the backpack that lies as an item in slot `at`.
    pub fn backpack_at(&self, at: usize) -> Option<Bag> {
        match self.grid.get(at).copied().flatten()? {
            SlotEntry::Stack {
                stuff: Stuff::Backpack(bag),
                ..
            } => Some(bag),
            _ => None,
        }
    }
}
