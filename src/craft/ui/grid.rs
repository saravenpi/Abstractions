//! The grid of the pack and the cell every item sits in: on the pack grid, the hotbar, the armor
//! slots and in a chest. A cell is a [`Spot`] the mouse picks up from, puts down on, drags from
//! and drops on, and its tooltip names its item.
//!
//! The grid draws a cell for every slot under [`Pack::capacity`] behind the hotbar, six to a
//! row, so a pack that grows gets its new rows with no change here.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::drag::Spot;
use super::glyph::wear_bar;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use super::seen::tip;
use super::slots;
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::ui::{Filled, Look, Role, Selected, TipText, text, theme};

/// Width and height in pixels of one cell.
pub const CELL: f32 = 56.0;

/// Cells in a row of the grid.
pub const COLS: usize = 6;

/// Pixels between two cells of the grid.
pub const GAP: f32 = theme::S2;

/// Width in pixels of the grid: its cells and the gaps between them.
pub const GRID: f32 = COLS as f32 * CELL + (COLS as f32 - 1.0) * GAP;

/// What a cell shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Face {
    /// The picture of the item.
    pub preview: Option<ItemPreview>,
    /// The words in the corner and their colour: a count, the rounds loaded, a defense.
    pub badge: Option<(String, Color)>,
    /// How worn a tool is, from 0 to 1.
    pub wear: Option<f32>,
    /// The word an empty cell shows, such as the body part of an armor slot.
    pub tag: Option<&'static str>,
    /// The words of its tooltip: the name of the item and one short detail. Empty for none.
    pub tip: String,
    /// The hotbar slot whose number key shows in its top left corner, if it is one.
    pub number: Option<usize>,
    /// Whether the accent bar along its foot marks it as the held hotbar slot.
    pub mark: bool,
}

/// Marks a cell of the chest screen, which the chest draws again in place, not the pack screen.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct OnChest;

/// What a cell was last drawn from: its face and whether it was chosen. A cell is drawn again in
/// place when this changes, so it keeps its entity, its hover and its tint across a move.
#[derive(Component, Debug, Clone, PartialEq, Default)]
pub struct Drawn {
    /// What it shows.
    pub face: Face,
    /// Whether it is the chosen cell.
    pub chosen: bool,
}

/// Returns the words in the corner of the cell of `entry` and their colour.
fn badge(pack: &Pack, entry: &SlotEntry) -> Option<(String, Color)> {
    match *entry {
        SlotEntry::Stack { count, .. } => Some((format!("{count}"), theme::TEXT)),
        SlotEntry::Gun(id) => {
            let gun = pack.gun(id)?;
            let color = [theme::ACCENT, theme::TEXT_2][usize::from(gun.loaded == 0)];
            let rounds = format!("{}/{}", gun.loaded, gun.kind.stats().capacity);
            Some((rounds, color))
        }
        SlotEntry::Tool(_) => None,
        SlotEntry::Armor(id) => {
            let defense = (pack.armor(id)?.defense() * 100.0).round() as u32;
            Some((format!("{defense}%"), theme::ACCENT))
        }
    }
}

/// Returns what the cell of `entry` shows: its picture, its corner words and the wear of a tool
/// used at `place`. An empty slot shows nothing.
pub fn face(pack: &Pack, entry: Option<&SlotEntry>, place: &Place) -> Face {
    let wear = entry.and_then(|entry| match *entry {
        SlotEntry::Tool(id) => pack.item(id).and_then(|item| item.worn(place)),
        _ => None,
    });
    Face {
        preview: entry.and_then(|entry| ItemPreview::from_slot(pack, entry)),
        badge: entry.and_then(|entry| badge(pack, entry)),
        wear,
        tip: entry
            .map(|entry| tip(pack, entry, place))
            .unwrap_or_default(),
        ..default()
    }
}

/// Returns a node pinned to a corner of its cell, `left`, `right` and `bottom` of its edges.
fn corner(left: Val, right: Val, bottom: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        right,
        bottom,
        ..default()
    }
}

/// Spawns the marks of a cell: the accent bar down the side of a `chosen` one, the key `number`
/// of a hotbar slot and the accent bar along the foot of the held one, `held`.
fn marks(cell: &mut ChildSpawner, (number, held): (Option<usize>, bool), chosen: bool) {
    if chosen {
        let bar = Node {
            width: px(theme::S1),
            top: px(theme::RADIUS_S),
            ..corner(px(0), auto(), px(theme::RADIUS_S))
        };
        cell.spawn((bar, BackgroundColor(theme::ACCENT)));
    }
    if let Some(at) = number {
        cell.spawn(slots::number(at));
    }
    if held {
        cell.spawn(slots::mark());
    }
}

/// Spawns what `face` shows inside a cell, with the marks of a `chosen` one drawn over the
/// picture and under the corner words.
fn fill(cell: &mut ChildSpawner, face: Face, chosen: bool) {
    let marked = (face.number, face.mark);
    if let Some(item) = face.preview {
        cell.spawn(preview_badge(item, CELL - theme::S3, false));
    } else if let Some(tag) = face.tag {
        cell.spawn(text(tag, Role::Small, theme::TEXT_2));
    }
    marks(cell, marked, chosen);
    if let Some((words, color)) = face.badge {
        let words = text(words, Role::Small, color);
        let at = corner(auto(), px(theme::S1), px(0));
        cell.spawn((at, words, TextLayout::no_wrap()));
    }
    if let Some(worn) = face.wear {
        let at = corner(px(theme::S1), auto(), px(theme::S1));
        cell.spawn((at, children![wear_bar(CELL - theme::S2, worn)]));
    }
}

/// A cell at `spot` that shows `face`: a rounded square on the raised glass of a slot, full or
/// empty, tinted under the pointer and while `chosen`, with the tooltip of its item. The mouse
/// picks up from it, puts down on it and drags from it and onto it.
pub fn cell(spot: Spot, face: Face, chosen: bool) -> impl Bundle {
    let node = Node {
        width: px(CELL),
        height: px(CELL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let look = (Hovered::default(), Look::default(), Filled);
    let words = TipText(face.tip.clone());
    let drawn = Drawn {
        face: face.clone(),
        chosen,
    };
    let spawn = SpawnWith(move |cell: &mut ChildSpawner| fill(cell, face, chosen));
    (
        (spot, drawn),
        look,
        words,
        Selected(chosen),
        BackgroundColor(theme::GLASS_RAISED),
        node,
        Children::spawn(spawn),
    )
}

/// Draws `cell` again in place when it is to show `face`, `chosen` or not, and `drawn` says it
/// shows something else: its tooltip, its tint and what it holds change, the cell stays.
pub fn redraw(commands: &mut Commands, cell: Entity, drawn: &mut Drawn, next: Drawn) {
    if *drawn == next {
        return;
    }
    let Drawn { face, chosen } = next.clone();
    let tip = TipText(face.tip.clone());
    let spawn = SpawnWith(move |cell: &mut ChildSpawner| fill(cell, face, chosen));
    let mut held = commands.entity(cell);
    held.despawn_children();
    held.insert((tip, Selected(chosen), Children::spawn(spawn)));
    *drawn = next;
}

/// Returns the pack slot the arrow keys reach from slot `at` by `down` rows and `side` columns in
/// the grid of a pack of `capacity` slots, hotbar included, wrapping around at its edges.
pub fn stepped(at: usize, (down, side): (isize, isize), capacity: usize) -> usize {
    let stored = capacity.saturating_sub(BAR_SLOTS);
    let cols = COLS as isize;
    let rows = stored.div_ceil(COLS).max(1) as isize;
    let offset = at.saturating_sub(BAR_SLOTS) as isize;
    let row = (offset / cols + down).rem_euclid(rows);
    let col = (offset % cols + side).rem_euclid(cols);
    BAR_SLOTS + ((row * cols + col) as usize).min(stored.saturating_sub(1))
}
