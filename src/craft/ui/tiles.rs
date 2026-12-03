//! The tabs of the heading zone and the intent tiles of the Craft tab drawn. The three tabs, Pack,
//! Craft and Recipes, are words of the page title size, the open one lit, then the Tab key that
//! moves to the next. Craft names in small words where it makes things: by hand, or the station
//! in reach. The four tiles sit side by side, each with the icon of its intent, its name and what
//! its head must be, the chosen one lit.

use bevy::prelude::*;

use super::bench::{INTENTS, Pane};
use super::click::Press;
use super::intent;
use crate::craft::build::Intent;
use crate::craft::build::station::Station;
use crate::ui::{Role, Selected, Tone, frame, icon_slot, key_cap, label, theme};

/// Returns the node of a tile: a share of the row, the icon and the words on the icon line.
fn node() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        height: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::INSET)),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// Returns the tile of `intent`, chosen or not: its icon, its name and what its head must be.
fn tile(intent: Intent, chosen: bool) -> impl Bundle {
    let words = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let name = label(intent::name(intent), Role::Body, Tone::Plain);
    let need = label(intent::need(intent), Role::Small, Tone::Muted);
    (
        Press::Intent(intent),
        frame(),
        Selected(chosen),
        node(),
        children![
            icon_slot(Some(intent::icon(intent)), Tone::Plain),
            (words, children![name, need])
        ],
    )
}

/// Spawns the four intent tiles under `parent`, `chosen` lit.
pub fn intents(parent: &mut ChildSpawnerCommands, chosen: Intent) {
    for one in INTENTS {
        parent.spawn(tile(one, one == chosen));
    }
}

/// Returns the tab of `pane` named `name`, lit when it is the `open` one.
fn tab(pane: Pane, name: &str, open: Pane) -> impl Bundle {
    let node = Node {
        height: px(theme::LINE_HEADING),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::INSET)),
        ..default()
    };
    (
        Press::Pane(pane),
        frame(),
        Selected(pane == open),
        node,
        children![label(name, Role::Heading, Tone::Muted)],
    )
}

/// The names of the three tabs, in the order Tab moves through them.
pub const TAB_NAMES: [(Pane, &str); 3] = [
    (Pane::Pack, "Pack"),
    (Pane::Craft, "Craft"),
    (Pane::Recipes, "Recipes"),
];

/// Returns where the Craft tab makes things with `station` in reach, in small words beside its
/// name: "by hand" away from every station, else the name of the station.
pub fn craft_place(station: Option<Station>) -> &'static str {
    station.map_or("by hand", Station::name)
}

/// Spawns the three tabs under `parent`, `open` lit, where Craft makes things with `station` in
/// reach, and the key that moves to the next tab. `parent` is a line of heading text, so the
/// small words stand on the baseline of the tabs.
pub fn tabs(parent: &mut ChildSpawnerCommands, open: Pane, station: Option<Station>) {
    for (pane, name) in TAB_NAMES {
        parent.spawn(tab(pane, name, open));
        if pane == Pane::Craft {
            parent.spawn(label(craft_place(station), Role::Small, Tone::Muted));
        }
    }
    parent.spawn(key_cap(KeyCode::Tab));
}
