//! What the open screen keeps between frames: the tab the keys drive, the cursor of the pack, the
//! chosen category and recipe, and which recipes a tab lists.

use bevy::prelude::*;

use super::drag::Spot;
use super::stock::Group;
use crate::craft::build::book::Book;
use crate::craft::build::catalog::{Blueprint, Category};
use crate::craft::build::learn::{Shelf, shelf};
use crate::craft::build::station::{Station, refused};
use crate::craft::matter::Mineral;

/// The three tabs of the screen. The keys drive one of them at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pane {
    /// What the robot carries.
    #[default]
    Pack,
    /// What can be made where the robot stands: by hand, or everything at a station.
    Craft,
    /// The guide: every recipe the robot knows and the goals, with where each is made. It makes
    /// nothing.
    Recipes,
}

impl Pane {
    /// Returns the tab after this one, wrapping around: Pack, Craft, Recipes.
    pub fn next(self) -> Pane {
        match self {
            Pane::Pack => Pane::Craft,
            Pane::Craft => Pane::Recipes,
            Pane::Recipes => Pane::Pack,
        }
    }

    /// Returns the tab whose nodes draw this one: the guide is drawn on the recipe catalog of
    /// Craft, read only.
    pub fn drawn_on(self) -> Pane {
        match self {
            Pane::Recipes => Pane::Craft,
            other => other,
        }
    }
}

/// The categories the guide shows: no Craftable, since the guide makes nothing.
pub const GUIDE_CATEGORIES: [Category; 5] = [
    Category::All,
    Category::Basics,
    Category::Weapons,
    Category::Armor,
    Category::Base,
];

/// Which recipes a list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// What can be made at this station, or by hand with none: known recipes not refused here.
    Here(Option<Station>),
    /// The guide: every known recipe, wherever it is made, and the goals to learn next.
    Guide,
}

impl Listing {
    /// Returns what `pane` lists with `station` in reach: the guide on Recipes, else what can be
    /// made here.
    pub fn of(pane: Pane, station: Option<Station>) -> Listing {
        match pane {
            Pane::Recipes => Listing::Guide,
            _ => Listing::Here(station),
        }
    }

    /// Returns true when this list shows `bp` for `book`.
    pub fn lists(self, book: &Book, bp: &Blueprint) -> bool {
        match self {
            Listing::Here(station) => {
                shelf(book, bp) == Shelf::Known && refused(bp, station).is_none()
            }
            Listing::Guide => shelf(book, bp) != Shelf::Hidden,
        }
    }

    /// Returns the category pills of this list, in order.
    pub fn categories(self) -> &'static [Category] {
        match self {
            Listing::Here(_) => &Category::ALL,
            Listing::Guide => &GUIDE_CATEGORIES,
        }
    }
}

/// What the pointer holds: a count of the item in a spot. The item stays in its spot until it is
/// put down, so letting go of it returns it and nothing is ever lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// The spot the item lies in.
    pub from: Spot,
    /// How many units of it the pointer holds: one for anything that is not a stack.
    pub count: u16,
}

/// The state of the open screen.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Bench {
    /// The tab the keys drive.
    pub pane: Pane,
    /// What the last action did, in words.
    pub note: String,
    /// The chosen slot of the pack, lit in the list and in the grid, or none.
    pub selected_slot: Option<usize>,
    /// What the pointer holds, picked up from a slot of the pack, the doll or the back.
    pub held: Option<Held>,
    /// Active workshop filter category tab.
    pub category: Category,
    /// Selected recipe index within the active workshop category list.
    pub recipe_idx: usize,
    /// The group the list of the pack shows alone, or none for every group.
    pub group: Option<Group>,
    /// What is typed in the search of the list of the pack.
    pub pack_search: String,
    /// The ore chosen in the workshop: the slug of mineral bullets, and the plate, barrel or head
    /// of a recipe that allows it, when the pack holds it.
    pub bullet_mineral: Mineral,
}

impl Default for Bench {
    /// Returns the pack pane with its first row selected, the workshop ready for crafting.
    fn default() -> Self {
        Self {
            pane: Pane::Pack,
            note: String::new(),
            selected_slot: None,
            held: None,
            category: Category::All,
            recipe_idx: 0,
            group: None,
            pack_search: String::new(),
            bullet_mineral: Mineral::Basalt,
        }
    }
}

impl Bench {
    /// Returns what the open tab lists with `station` in reach.
    pub fn listing(&self, station: Option<Station>) -> Listing {
        Listing::of(self.pane, station)
    }
}
