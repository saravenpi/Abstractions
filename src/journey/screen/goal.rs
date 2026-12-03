//! The goal across the top of the screen, always in view: the current quest step, what to do
//! with its key, how far the quests are, and the action that skips the step. Once the quests
//! are over it says so and where to look next.

use bevy::prelude::*;

use super::foot::Press;
use super::hands::SKIP;
use super::words::{OVER, met, so_far};
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};
use crate::ui::{Icon, Role, Tone, action, empty_state, key_text, picture, stat, text, theme};

/// The name and the words of the current step, which wrap in the room left of the meters.
fn said(step: &quest::Step, progress: &Progress) -> impl Bundle {
    let column = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S1),
        ..default()
    };
    let name = text(quest::title(step, progress), Role::Body, theme::TEXT);
    let line = key_text(step.line(), Role::Small, theme::TEXT);
    (column, children![name, line])
}

/// Spawns the meters of the goal: the quests met out of all, and the count of the step when
/// it is counted.
fn meters(parent: &mut ChildSpawnerCommands, step: &quest::Step, progress: &Progress) {
    let column = Node {
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let (behind, all) = (met(progress), quest::CHAIN.len());
    let share = behind as f32 / all.max(1) as f32;
    let count = tree::find(step.node).and_then(|node| so_far(node, progress));
    parent.spawn(column).with_children(|column| {
        column.spawn(stat("Quests", share, format!("{behind} of {all}")));
        if let Some((share, count)) = count {
            column.spawn(stat("So far", share, count));
        }
    });
}

/// Writes the goal: the current step beside its meters and its skip action, or the words that
/// say the quests are over.
pub fn write(parent: &mut ChildSpawnerCommands, progress: &Progress) {
    let Some(step) = quest::current(progress) else {
        parent.spawn(empty_state(Icon::Check, "Quests done", OVER));
        return;
    };
    parent.spawn(picture(Icon::Route, theme::TEXT, theme::ICON));
    parent.spawn(said(step, progress));
    meters(parent, step, progress);
    let skip = action(Icon::ChevronRight, "Skip step", SKIP, Tone::Plain);
    parent.spawn((Press::Skip, skip));
}
