//! The panel on the right of the screen, always in view: the chosen entry by name at its top,
//! then, in the part that scrolls, what to do for it, what it asks, how far it is, why it is
//! locked, what it needs and what it opens.

use bevy::prelude::*;

use super::order::{node_at, opens};
use super::shape::tile;
use super::words::{so_far, why_locked};
use super::{List, View};
use crate::journey::node::Node as Achievement;
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};
use crate::ui::{
    Icon, Role, Tone, caps, empty_state, entry, key_text, notice_row, stat, text, theme,
};

/// What the panel says of an achievement that opens nothing more.
pub const LAST: &str = "Nothing more: this is the end of its path.";

/// Returns the line under the name of the chosen entry: its place in the quests, or its branch,
/// then how it stands.
pub fn kind(view: &View, node: &Achievement, progress: &Progress) -> String {
    let standing = progress.standing(node).word();
    match view.list {
        List::Quests => format!(
            "Step {} of {}, {standing}",
            view.quest + 1,
            quest::CHAIN.len()
        ),
        List::Achievements => format!("{}, {standing}", node.branch.name()),
    }
}

/// Writes the top of the panel: the tile and the name of the chosen entry, or why none is.
pub fn head(parent: &mut ChildSpawnerCommands, progress: &Progress, view: &View) {
    let Some(node) = node_at(view.list, view.chosen()) else {
        let why = "Choose an entry on the left with the arrows or a click.";
        parent.spawn(empty_state(Icon::Info, "Nothing chosen", why));
        return;
    };
    let row = Node {
        width: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(theme::S3),
        ..default()
    };
    let column = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let name = text(node.name, Role::Body, theme::TEXT);
    let under = text(kind(view, node, progress), Role::Small, theme::TEXT_2);
    let words = (column, children![name, under]);
    parent.spawn((
        row,
        children![tile(node.icon, progress.standing(node)), words],
    ));
}

/// Writes what to do for the chosen step, with its key, when the quests are open.
fn to_do(column: &mut ChildSpawnerCommands, view: &View) {
    let step = quest::CHAIN
        .get(view.quest)
        .filter(|_| view.list == List::Quests);
    let Some(step) = step else {
        return;
    };
    column.spawn(caps("What to do"));
    column.spawn(key_text(step.line(), Role::Small, theme::TEXT));
}

/// Writes what `node` asks, how far along it is, and why it is locked when it is.
fn asks(column: &mut ChildSpawnerCommands, node: &Achievement, progress: &Progress) {
    column.spawn(caps("Goal"));
    column.spawn(text(node.sentence, Role::Small, theme::TEXT));
    if let Some((share, count)) = so_far(node, progress) {
        column.spawn(stat("So far", share, count));
    }
    if let Some(names) = why_locked(node, progress) {
        let words = format!("Locked. Do {names} first.");
        column.spawn(notice_row(
            Icon::Info,
            text(words, Role::Small, theme::TEXT),
        ));
    }
}

/// Writes what `node` needs, each by its name with a check once it is done.
fn needs(column: &mut ChildSpawnerCommands, node: &Achievement, progress: &Progress) {
    if node.needs.is_empty() {
        return;
    }
    column.spawn(caps("Needs"));
    for need in node.needs.iter().filter_map(|id| tree::find(id)) {
        let (mark, tone) = match progress.is_done(need.id) {
            true => (Some(Icon::Check), Tone::Plain),
            false => (None, Tone::Muted),
        };
        column.spawn(entry(mark, need.name, Role::Small, tone));
    }
}

/// Writes what doing `node` opens, each by its icon and name, or that it opens nothing more.
fn unlocks(column: &mut ChildSpawnerCommands, node: &Achievement) {
    column.spawn(caps("Opens"));
    let after = opens(node);
    if after.is_empty() {
        column.spawn(text(LAST, Role::Small, theme::TEXT_2));
    }
    for next in after {
        column.spawn(entry(next.icon, next.name, Role::Small, Tone::Plain));
    }
}

/// Writes the middle of the panel, which scrolls when it is long.
pub fn body(parent: &mut ChildSpawnerCommands, progress: &Progress, view: &View) {
    let Some(node) = node_at(view.list, view.chosen()) else {
        return;
    };
    let column = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    parent.spawn(column).with_children(|column| {
        to_do(column, view);
        asks(column, node, progress);
        needs(column, node, progress);
        unlocks(column, node);
    });
}
