//! What the screen says beside the tree: the current quest step, and over the picture the count
//! of each branch, or on a first visit the words that say where to start.

use bevy::prelude::*;

use super::hands::SKIP;
use crate::journey::node::Branch;
use crate::journey::progress::Progress;
use crate::journey::quest;
use crate::journey::tree;
use crate::ui::{Icon, Tone, caps, empty_state, entry, key_hint, key_text, text, theme};

/// What the screen says once every step is met or skipped.
pub const OVER: &str = "The first hour is done. The tree has more to find.";

/// What the screen says on a first visit, in place of the counts.
pub const START: &str =
    "Follow the quest on the right, or pick any node marked Next. Nothing here is required.";

/// Returns how many nodes of `branch` are done, and how many it has.
pub fn count(branch: Branch, progress: &Progress) -> (usize, usize) {
    let own = tree::nodes().filter(|node| node.branch == branch);
    let done = own.clone().filter(|node| progress.is_done(node.id));
    (done.count(), own.count())
}

/// Returns true on a first visit: nothing is done past the landing and the first look at the
/// journey.
pub fn fresh(progress: &Progress) -> bool {
    let early = |id: &str| id == tree::ROOT || id == quest::CHAIN[0].node;
    tree::nodes().all(|node| early(node.id) || !progress.is_done(node.id))
}

/// Writes the current quest step: its place in the chain, what to do with its key, and the key
/// that skips it. Once the chain is over it says so.
pub fn step(card: &mut ChildSpawnerCommands, progress: &Progress) {
    card.spawn(caps("Quest"));
    let Some(step) = quest::current(progress) else {
        card.spawn(text(OVER, theme::FONT_SMALL, theme::TEXT_2));
        return;
    };
    let place = quest::title(step, progress);
    card.spawn(text(place, theme::FONT_SMALL, theme::TEXT_2));
    card.spawn(key_text(step.line(), theme::FONT_SMALL, theme::TEXT));
    card.spawn(key_hint("Skip this step", SKIP));
}

/// The count of `branch`: its icon, its name and how many of its nodes are done.
fn tally(branch: Branch, progress: &Progress) -> impl Bundle {
    let (done, all) = count(branch, progress);
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        min_height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        ..default()
    };
    let said = (
        text(format!("{done} of {all}"), theme::FONT_SMALL, theme::TEXT_2),
        TextLayout::no_wrap(),
    );
    let name = entry(branch.icon(), branch.name(), theme::FONT_SMALL, Tone::Plain);
    (row, children![name, said])
}

/// Writes the line over the picture: on a first visit where to start, in words, and after
/// that the count of each branch.
pub fn tallies(line: &mut ChildSpawnerCommands, progress: &Progress) {
    if fresh(progress) {
        line.spawn(empty_state(Icon::Route, "Your journey starts here", START));
        return;
    }
    for branch in Branch::ALL {
        line.spawn(tally(branch, progress));
    }
}
