//! The details of the chosen slot, on the right of the Pack tab: its picture large, its name and
//! what it is, then its facts. What each kind of item shows is in `kinds`; what can be done with
//! it is in `offers`. With no slot chosen, the details are the robot's.

mod kinds;
pub mod offers;

use bevy::prelude::*;

use super::figure::robot;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::ui::sheet_title;
use kinds::{inspect_armor, inspect_gun, inspect_stack, inspect_tool};

/// Width in pixels of the label column of a bar of the details, wide enough for "Toughness".
pub const BAR_LABEL: f32 = 96.0;

/// Width and height in pixels of the picture of the chosen item.
pub const PICTURE: f32 = 128.0;

/// Spawns the head of the details: the `title` of the item and the line under it on top, where
/// the map puts its titles, then its picture large and centred.
fn header(parent: &mut ChildSpawnerCommands, preview: ItemPreview, title: &str, subtitle: &str) {
    let stage = Node {
        width: percent(100),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        ..default()
    };
    parent.spawn(sheet_title(title, subtitle));
    parent.spawn((stage, children![preview_badge(preview, PICTURE, false)]));
}

/// Returns where slot `at` is: on the hotbar with its number, or in the pack.
pub fn whereabouts(at: usize) -> String {
    match at < BAR_SLOTS {
        true => format!("hotbar slot {}", at + 1),
        false => "in the pack".to_string(),
    }
}

/// Returns slot `at` of `pack` with what it holds, or nothing while no slot is chosen or the
/// slot is empty.
pub fn chosen(pack: &Pack, at: Option<usize>) -> Option<(usize, SlotEntry)> {
    at.and_then(|at| {
        pack.grid
            .get(at)
            .copied()
            .flatten()
            .map(|entry| (at, entry))
    })
}

/// Spawns the details of slot `at` of `pack` under `parent`, a tool's wear read at `place`, or
/// the robot's while no slot holds something.
pub fn inspect_slot(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    at: Option<usize>,
    place: &Place,
) {
    let Some((at, entry)) = chosen(pack, at) else {
        parent.spawn(robot());
        return;
    };
    inspect_entry(parent, pack, entry, (place, &whereabouts(at)));
}

/// Spawns the details of `entry`, an item of `pack`, under `parent`: a tool's wear read at
/// `place`, and `found`, where it lies, as "in the pack" or "in the chest".
pub fn inspect_entry(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    entry: SlotEntry,
    (place, found): (&Place, &str),
) {
    match entry {
        SlotEntry::Tool(id) => inspect_tool(parent, pack, (id, found), place),
        SlotEntry::Gun(id) => inspect_gun(parent, pack, (id, found)),
        SlotEntry::Armor(id) => inspect_armor(parent, pack, (id, found)),
        SlotEntry::Stack {
            stuff,
            material,
            count,
        } => inspect_stack(parent, (&stuff, &material), (count, found)),
    }
}
