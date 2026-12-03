//! The shelf on the left of the screen: the two tabs over the list of the open tab, which alone
//! scrolls. Each row shows the tile of its achievement, its name and how it stands: done, the
//! current step, next with its count and a meter, or what it needs first. The achievements are
//! grouped under the name of their branch and its count.

use bevy::prelude::*;

use super::order::{achievements, len};
use super::shape::{row, tile};
use super::words::{count, node_words, so_far, step_words};
use super::{List, View};
use crate::journey::node::{Branch, Node as Achievement, Standing};
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};
use crate::ui::{
    Icon, Reveal, Role, Selected, Tone, action, caps, empty_state, frame, label, meter, text, theme,
};

/// Marks a row of the list: a click chooses the entry at this place of the open list.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry(pub usize);

/// Marks a tab: a click opens its list.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tab(pub List);

/// The tabs, each with its icon, its name and the key that opens it.
const TABS: [(List, Icon, &str, KeyCode); 2] = [
    (List::Quests, Icon::Route, "Quests", KeyCode::ArrowLeft),
    (
        List::Achievements,
        Icon::Star,
        "Achievements",
        KeyCode::ArrowRight,
    ),
];

/// Writes the tabs, the one of the `open` list chosen.
pub fn tabs(parent: &mut ChildSpawnerCommands, open: List) {
    let bar = Node {
        flex_wrap: FlexWrap::Wrap,
        flex_shrink: 0.0,
        column_gap: px(theme::S2),
        row_gap: px(theme::S1),
        margin: UiRect::bottom(px(theme::S3)),
        ..default()
    };
    parent.spawn(bar).with_children(|bar| {
        for (list, symbol, words, key) in TABS {
            let pill = action(symbol, words, key, Tone::Plain);
            bar.spawn((Tab(list), Selected(list == open), pill));
        }
    });
}

/// How a row stands: the standing of its achievement, the words under its name, and the share
/// its meter shows when it has one.
type Said = (Standing, String, Option<f32>);

/// One row of the list at `place`: the tile of `node` beside its name and `said`, how it
/// stands, with a meter when it is counted and under way. The chosen row is brought into view.
fn entry_row(place: usize, node: &Achievement, said: Said, chosen: bool) -> impl Bundle {
    let (standing, words, share) = said;
    let column = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S1),
        ..default()
    };
    let tone = [Tone::Plain, Tone::Muted][usize::from(standing == Standing::Locked)];
    let gauge = Node {
        display: [Display::None, Display::Flex][usize::from(share.is_some())],
        ..default()
    };
    let lines = children![
        text(node.name, Role::Body, Tone::Plain),
        text(words, Role::Small, tone),
        (
            gauge,
            children![meter(theme::span(2), share.unwrap_or(0.0))]
        )
    ];
    let parts = children![tile(node.icon, standing), (column, lines)];
    (Entry(place), frame(), Selected(chosen), row(), parts)
}

/// Spawns the row at `place` under `list`, marked to be brought into view when `chosen`.
fn spawn_row(
    list: &mut ChildSpawnerCommands,
    place: usize,
    node: &Achievement,
    said: Said,
    chosen: bool,
) {
    let mut spawned = list.spawn(entry_row(place, node, said, chosen));
    if chosen {
        spawned.insert(Reveal);
    }
}

/// Spawns the steps of the quests, in the order of the chain.
fn quests(list: &mut ChildSpawnerCommands, progress: &Progress, chosen: usize) {
    for (at, step) in quest::CHAIN.iter().enumerate() {
        let Some(node) = tree::find(step.node) else {
            continue;
        };
        let share = so_far(node, progress).map(|(share, _)| share);
        let said = (progress.standing(node), step_words(at, progress), share);
        spawn_row(list, at, node, said, at == chosen);
    }
}

/// The heading of `branch` in the list: its name in capitals, and how many of its achievements
/// are done.
fn branch_head(branch: Branch, progress: &Progress) -> impl Bundle {
    let (done, all) = count(branch, progress);
    let line = Node {
        width: percent(100),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        margin: UiRect::top(px(theme::S3)),
        padding: UiRect::horizontal(px(theme::S2)),
        ..default()
    };
    let said = label(format!("{done} of {all}"), Role::Small, theme::TEXT_2);
    (line, children![caps(branch.name()), said])
}

/// Spawns the achievements, branch by branch, each branch under its heading.
fn grouped(list: &mut ChildSpawnerCommands, progress: &Progress, chosen: usize) {
    let order = achievements();
    for branch in Branch::ALL {
        list.spawn(branch_head(branch, progress));
        for (place, at) in order.iter().enumerate() {
            let Some(node) = tree::at(*at).filter(|node| node.branch == branch) else {
                continue;
            };
            let share = so_far(node, progress).map(|(share, _)| share);
            let said = (progress.standing(node), node_words(node, progress), share);
            spawn_row(list, place, node, said, place == chosen);
        }
    }
}

/// Writes the list of the open tab of `view`, or why it is empty.
pub fn list(parent: &mut ChildSpawnerCommands, progress: &Progress, view: &View) {
    if len(view.list) == 0 {
        let why = "The game lists nothing here yet. Switch tabs with the arrows.";
        parent.spawn(empty_state(Icon::Info, "Nothing to show", why));
        return;
    }
    let column = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S1),
        ..default()
    };
    parent.spawn(column).with_children(|list| match view.list {
        List::Quests => quests(list, progress, view.quest),
        List::Achievements => grouped(list, progress, view.node),
    });
}
