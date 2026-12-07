//! The list on the left of the Pack tab: one row for every filled slot of the pack, the hotbar
//! first, grouped under Tools, Arms, Armour and Materials, narrowed by the group tabs and by the
//! search. A row stands for its slot, so choosing a row chooses the cell of the grid and the
//! other way round, as a row of the map and its body light each other.

use super::lines::stuff_name;
use super::models::ItemPreview;
use crate::craft::build::Place;
use crate::craft::matter::Stuff;
use crate::craft::pack::{Pack, SlotEntry};
use crate::life::Life;
use crate::ui::matches;

/// A group of the list, and the tab that shows it alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// Made tools.
    Tools,
    /// Firearms and what they fire.
    Arms,
    /// Armour pieces and backpacks.
    Armour,
    /// Stone, wood, tissue and what is placed.
    Materials,
}

impl Group {
    /// Every group, in the order of the list and of the tabs.
    pub const ALL: [Group; 4] = [Group::Tools, Group::Arms, Group::Armour, Group::Materials];

    /// Returns the name of the group, as its tab and its heading say it.
    pub fn name(self) -> &'static str {
        match self {
            Group::Tools => "Tools",
            Group::Arms => "Arms",
            Group::Armour => "Armour",
            Group::Materials => "Materials",
        }
    }

    /// Returns the group of a carried stack of `stuff`.
    fn of_stuff(stuff: &Stuff) -> Group {
        match stuff {
            Stuff::Bullet(_) | Stuff::Round(..) | Stuff::Charge(_) => Group::Arms,
            Stuff::Backpack(_) => Group::Armour,
            Stuff::Device(_) => Group::Tools,
            _ => Group::Materials,
        }
    }

    /// Returns the group of what lies in a slot.
    pub fn of(entry: &SlotEntry) -> Group {
        match entry {
            SlotEntry::Tool(_) => Group::Tools,
            SlotEntry::Gun(_) => Group::Arms,
            SlotEntry::Armor(_) => Group::Armour,
            SlotEntry::Stack { stuff, .. } => Group::of_stuff(stuff),
        }
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The slot of the pack it stands for.
    pub at: usize,
    /// Its group.
    pub group: Group,
    /// The name of what lies there.
    pub name: String,
    /// The short fact at its right end: a count, the rounds loaded, a defense or the condition.
    pub fact: String,
    /// Its picture.
    pub preview: Option<ItemPreview>,
}

/// Returns a share from 0 to 1 as a whole percent.
fn percent(share: f32) -> String {
    format!("{}%", (share * 100.0).round() as i32)
}

/// Returns the name and the fact of what lies in a slot of `pack`, a tool's condition read at
/// `place` and a tissue named after its species on the planet of `life`.
fn said(
    pack: &Pack,
    entry: &SlotEntry,
    (place, life): (&Place, Option<(&Life, u64)>),
) -> (String, String) {
    match *entry {
        SlotEntry::Tool(id) => pack.item(id).map(|item| {
            let worn = item
                .worn(place)
                .map_or_else(String::new, |w| percent(1.0 - w));
            (item.name(), worn)
        }),
        SlotEntry::Gun(id) => pack.gun(id).map(|gun| {
            let rounds = format!("{}/{}", gun.loaded, gun.kind.stats().capacity);
            (gun.name(), rounds)
        }),
        SlotEntry::Armor(id) => pack
            .armor(id)
            .map(|armor| (armor.name(), percent(armor.defense()))),
        SlotEntry::Stack { stuff, count, .. } => {
            Some((stuff_name(&stuff, life), format!("\u{d7}{count}")))
        }
    }
    .unwrap_or_default()
}

/// What narrows the list: the group of the open tab, none for every group, and the search.
pub type Narrow<'a> = (Option<Group>, &'a str);

/// Returns the rows of the list for `pack`: every filled slot, hotbar first, in the order of its
/// group and then of its slot, kept when it is in the group `only` and its name answers `query`.
pub fn entries(
    pack: &Pack,
    ground: (&Place, Option<(&Life, u64)>),
    (only, query): Narrow,
) -> Vec<Entry> {
    let filled = pack.grid.iter().enumerate();
    let filled = filled.filter_map(|(at, slot)| slot.as_ref().map(|entry| (at, entry)));
    let mut rows: Vec<Entry> = filled
        .map(|(at, entry)| {
            let (name, fact) = said(pack, entry, ground);
            let preview = ItemPreview::from_slot(pack, entry);
            let group = Group::of(entry);
            Entry {
                at,
                group,
                name,
                fact,
                preview,
            }
        })
        .filter(|row| only.is_none_or(|group| row.group == group))
        .filter(|row| matches(&row.name, query))
        .collect();
    rows.sort_by_key(|row| (row.group, row.at));
    rows
}

/// Returns the slots of `rows`, in the order the list shows them, for the arrow keys.
pub fn slots(rows: &[Entry]) -> Vec<usize> {
    rows.iter().map(|row| row.at).collect()
}

#[cfg(test)]
#[path = "tests_stock.rs"]
mod tests;
