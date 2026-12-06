//! The tabs of the screen in the bar on top, as the map shows its levels: three pills, Pack,
//! Craft and Recipes, the open one on the selection fill. The list of the Craft tab heads with
//! where it makes things: by hand, or at the station in reach.

use bevy::prelude::*;

use super::bench::Pane;
use super::click::Press;
use crate::craft::build::station::Station;
use crate::ui::tab_pill;

/// The tabs of the screen, in the order Tab moves through them.
pub const TAB_PANES: [Pane; 3] = [Pane::Pack, Pane::Craft, Pane::Recipes];

/// Returns where the Craft tab makes things with `station` in reach: "by hand" away from every
/// station, else the name of the station.
pub fn craft_place(station: Option<Station>) -> &'static str {
    station.map_or("by hand", Station::name)
}

/// Returns what the tab of `pane` says.
pub fn tab_name(pane: Pane) -> &'static str {
    match pane {
        Pane::Pack => "Pack",
        Pane::Craft => "Craft",
        Pane::Recipes => "Recipes",
    }
}

/// Returns the heading of the list of the Craft tab with `station` in reach: where it makes
/// things.
pub fn craft_head(station: Option<Station>) -> String {
    match station {
        Some(_) => format!("At {}", craft_place(station)),
        None => "By hand".to_string(),
    }
}

/// Spawns the three tabs under `parent`, `open` on the selection fill.
pub fn tabs(parent: &mut ChildSpawnerCommands, open: Pane) {
    for pane in TAB_PANES {
        let pill = tab_pill(tab_name(pane), pane == open);
        parent.spawn((Press::Pane(pane), pill));
    }
}
