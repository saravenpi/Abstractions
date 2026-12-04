//! The tabs of the heading zone drawn. The three tabs, Pack, Craft and Recipes, are words of the
//! page title size, the open one lit, then the Tab key that moves to the next. Craft names in
//! small words where it makes things: by hand, or the station in reach.

use bevy::prelude::*;

use super::bench::Pane;
use super::click::Press;
use crate::craft::build::station::Station;
use crate::ui::{Role, Selected, Tone, frame, key_cap, label, theme};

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
