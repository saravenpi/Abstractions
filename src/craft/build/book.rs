//! The recipe book of the robot: the recipes it learnt by carrying their key material, the
//! recipes it made at least once, and the one recipe it tracks while it gathers. The book rides
//! in the pack, so a world file keeps it with the pack and a server keeps it for each player, and
//! a robot that falls keeps what it learnt.

use std::collections::BTreeSet;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::catalog::Blueprint;
use super::catalog_craft::craft_blueprint;
use super::learn::{fresh, hidden};
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;

/// What the robot knows of the recipes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    /// The ids of the recipes learnt from a material carried.
    pub learnt: BTreeSet<String>,
    /// The ids of the recipes made at least once in this world.
    pub made: BTreeSet<String>,
    /// The id of the recipe tracked on the HUD, if any.
    pub tracked: Option<String>,
    /// True once the book was first filled from the pack: what the pack held before, a kit or a
    /// world saved before the book, is learnt without a word.
    pub opened: bool,
    /// The minerals that take a pickaxe to break whose first find in this world was told. A file
    /// from before 0.18 has none.
    pub veins: Vec<Mineral>,
}

impl Book {
    /// Returns true for a book that holds nothing, which a save leaves out.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Records that the recipe `id` was made, and returns true the first time. The recipe stops
    /// being tracked: what it was gathered for is made.
    pub fn made_now(&mut self, id: &str) -> bool {
        if self.tracked.as_deref() == Some(id) {
            self.tracked = None;
        }
        self.made.insert(id.to_string())
    }

    /// Tracks the recipe `id`, or stops tracking it when it is the one tracked: one at a time.
    pub fn track(&mut self, id: &str) {
        self.tracked = match self.tracked.as_deref() == Some(id) {
            true => None,
            false => Some(id.to_string()),
        };
    }

    /// Returns how many recipes of the catalogue are still to learn, goals left out.
    pub fn to_learn(&self) -> usize {
        hidden(self)
    }
}

/// Makes `times` batches of `bp` in `pack` with the ore `chosen`, as [`craft_blueprint`] does, and
/// records it in the book. The first time, the note says so and what the recipe is for: "First
/// Copper pickaxe. Tier 2. Breaks siderite...".
pub fn make(
    bp: &Blueprint,
    pack: &mut Pack,
    chosen: Mineral,
    times: u16,
) -> Result<String, &'static str> {
    let note = craft_blueprint(bp, pack, chosen, times)?;
    Ok(match pack.book.made_now(bp.id) {
        true => format!("First {}. {}", bp.name, bp.summary),
        false => note,
    })
}

/// Says which recipes were just learnt, by name, for the toast that tells them.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Learnt(pub Vec<&'static str>);

/// Teaches every recipe whose key material the pack now holds. The first time the book is filled,
/// once the pack has its kit, it says nothing; after that each new recipe is told.
pub(crate) fn learn(mut pack: ResMut<Pack>, mut told: MessageWriter<Learnt>) {
    if !pack.kitted {
        return;
    }
    let new = fresh(&pack.book, &pack);
    if new.is_empty() && pack.book.opened {
        return;
    }
    let quiet = !pack.book.opened;
    let book = &mut pack.book;
    book.opened = true;
    book.learnt.extend(new.iter().map(|bp| bp.id.to_string()));
    if !quiet && !new.is_empty() {
        told.write(Learnt(new.iter().map(|bp| bp.name).collect()));
    }
}
