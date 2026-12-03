//! The grid of the pack and the cell every item sits in: on the pack grid, the hotbar, the armor
//! slots and in a chest. A cell is a [`Spot`] the mouse picks up from, puts down on, drags from
//! and drops on, and its tooltip names its item.
//!
//! The grid draws a cell for every slot under [`Pack::capacity`] behind the hotbar, six to a
//! row, so a pack that grows gets its new rows with no change here.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::bench::Bench;
use super::drag::Spot;
use super::glyph::wear_bar;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use super::seen::{left, tip};
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::ui::{Filled, Icon, Look, Role, Selected, TipText, empty_state, text, theme};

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
        SlotEntry::Tool(id) => pack.item(id).map(|item| item.worn(place).0),
        _ => None,
    });
    Face {
        preview: entry.and_then(|entry| ItemPreview::from_slot(pack, entry)),
        badge: entry.and_then(|entry| badge(pack, entry)),
        wear,
        tag: None,
        tip: entry
            .map(|entry| tip(pack, entry, place))
            .unwrap_or_default(),
    }
}

/// Spawns what `face` shows inside a cell, with the accent bar of a `chosen` one.
fn fill(cell: &mut ChildSpawner, face: Face, chosen: bool) {
    let corner = |left: Val, right: Val, bottom: Val| Node {
        position_type: PositionType::Absolute,
        left,
        right,
        bottom,
        ..default()
    };
    if chosen {
        let bar = Node {
            width: px(theme::S1),
            top: px(theme::RADIUS_S),
            ..corner(px(0), auto(), px(theme::RADIUS_S))
        };
        cell.spawn((bar, BackgroundColor(theme::ACCENT)));
    }
    if let Some(item) = face.preview {
        cell.spawn(preview_badge(item, CELL - theme::S3, false));
    } else if let Some(tag) = face.tag {
        cell.spawn(text(tag, Role::Small, theme::TEXT_2));
    }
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
    let spawn = SpawnWith(move |cell: &mut ChildSpawner| fill(cell, face, chosen));
    (
        spot,
        look,
        words,
        Selected(chosen),
        BackgroundColor(theme::GLASS_RAISED),
        node,
        Children::spawn(spawn),
    )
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

/// Spawns the grid of the pack under `parent`: one cell per storage slot, empty ones as empty
/// squares and the slot the pointer holds from showing what is left in it, then why the pack is
/// empty when it is, with the key that gathers. The legend of the footer says what the mouse does.
pub fn pack_grid(parent: &mut ChildSpawnerCommands, pack: &Pack, bench: &Bench, place: &Place) {
    let grid = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(COLS as u16, CELL),
        column_gap: px(GAP),
        row_gap: px(GAP),
        margin: UiRect::bottom(px(theme::S2)),
        ..default()
    };
    let slots = BAR_SLOTS..pack.capacity();
    parent.spawn(grid).with_children(|grid| {
        for at in slots {
            let chosen = bench.selected_slot == Some(at);
            let shown = face(pack, left(pack, at, bench.held).as_ref(), place);
            grid.spawn(cell(Spot::Pack(at), shown, chosen));
        }
    });
    if pack.grid.iter().all(Option::is_none) && pack.armors.is_empty() {
        parent.spawn(empty_state(
            Icon::Pack,
            "The pack is empty",
            "Break rocks, chop trees or dig the ground to gather minerals and wood.",
        ));
        parent.spawn(super::legend::gather());
    }
}
