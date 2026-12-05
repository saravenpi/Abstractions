//! The list of the Pack tab drawn: the group tabs over it, then its rows under the heading of
//! their group, each with its picture, its name and its fact, the chosen one on the selection
//! fill. `stock` says which rows there are.

use bevy::prelude::*;

use super::click::Press;
use super::render3d::preview_badge;
use super::stock::{Entry, Group};
use super::view::LIST;
use crate::ui::{
    Icon, PickRow, clipped, empty_state, list_head, name_room, pick_row, tab_pill, theme,
};

/// Spawns the group tabs under `parent`: All, then each group, the `open` one on the selection
/// fill.
pub fn group_tabs(parent: &mut ChildSpawnerCommands, open: Option<Group>) {
    parent.spawn((Press::Group(None), tab_pill("All", open.is_none())));
    for group in Group::ALL {
        parent.spawn((
            Press::Group(Some(group)),
            tab_pill(group.name(), open == Some(group)),
        ));
    }
}

/// Returns the room in characters for the name of a row of the list, its fact `fact` long.
pub(super) fn room(fact: &str) -> usize {
    name_room(LIST - 2.0 * theme::S4, fact.chars().count())
}

/// Spawns why the list has no row under `parent`: the pack is `empty`, or nothing answers.
fn nothing(parent: &mut ChildSpawnerCommands, empty: bool) {
    let (title, why) = match empty {
        true => (
            "The pack is empty",
            "Break rocks, chop trees or dig the ground to gather.",
        ),
        false => ("Nothing here", "No item of this group answers the search."),
    };
    parent.spawn(empty_state(Icon::Pack, title, why));
}

/// Spawns `rows` under `parent`, each group under its heading, the row of slot `chosen` on the
/// selection fill, or why there is none while the pack is `empty` or nothing answers.
pub fn spawn_rows(
    parent: &mut ChildSpawnerCommands,
    rows: &[Entry],
    (chosen, empty): (Option<usize>, bool),
) {
    if rows.is_empty() {
        nothing(parent, empty);
    }
    let mut last = None;
    for row in rows {
        if last != Some(row.group) {
            parent.spawn(list_head(row.group.name()));
            last = Some(row.group);
        }
        let face = PickRow {
            title: clipped(&row.name, room(&row.fact)),
            fact: row.fact.clone(),
            selected: chosen == Some(row.at),
            dot: false,
        };
        let press = Press::Pick(row.at);
        match row.preview {
            Some(item) => parent.spawn((
                press,
                pick_row(preview_badge(item, theme::ICON, false), &face),
            )),
            None => parent.spawn((press, pick_row((), &face))),
        };
    }
}
