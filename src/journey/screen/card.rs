//! The card of the selected node: its name, how it stands, the sentence that says what to do,
//! how far along it is, and what must be done before it. The current quest step follows.

use bevy::prelude::*;

use super::side;
use crate::journey::node::{Node as Achievement, Standing};
use crate::journey::progress::Progress;
use crate::journey::tree;
use crate::ui::{Icon, Role, Tone, caps, entry, picture, stat, text, theme};

/// The name of `node` beside its icon.
fn title(node: &Achievement) -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        flex_shrink: 0.0,
        ..default()
    };
    let name = (
        text(node.name, Role::Body, theme::TEXT),
        TextLayout::no_wrap(),
    );
    (
        row,
        children![picture(node.icon, theme::TEXT, theme::ICON), name],
    )
}

/// Returns the words that say how far along `node` is: its count out of what it asks for.
pub fn so_far(node: &Achievement, progress: &Progress) -> String {
    let (has, of) = progress.share(node);
    format!("{has} of {of}")
}

/// Writes how `node` stands: in a word, then in its sentence, then its count when it has one
/// and is not done.
fn about(card: &mut ChildSpawnerCommands, node: &Achievement, progress: &Progress) {
    let standing = progress.standing(node);
    card.spawn(title(node));
    card.spawn(text(standing.word(), Role::Small, theme::TEXT_2));
    card.spawn(text(node.sentence, Role::Small, theme::TEXT));
    if node.counted() && standing != Standing::Done {
        let (has, of) = progress.share(node);
        let share = has as f32 / of.max(1) as f32;
        card.spawn(stat("So far", share, so_far(node, progress)));
    }
}

/// Writes what `node` needs: each node by its name, with a check once it is done.
fn needs(card: &mut ChildSpawnerCommands, node: &Achievement, progress: &Progress) {
    if node.needs.is_empty() {
        return;
    }
    card.spawn(caps("Needs"));
    for need in node.needs.iter().filter_map(|id| tree::find(id)) {
        let (mark, tone) = match progress.is_done(need.id) {
            true => (Some(Icon::Check), Tone::Plain),
            false => (None, Tone::Muted),
        };
        card.spawn(entry(mark, need.name, Role::Small, tone));
    }
}

/// Writes the card of the node at `selected` of the tree, then the current quest step.
pub fn write(card: &mut ChildSpawnerCommands, progress: &Progress, selected: usize) {
    if let Some(node) = tree::at(selected) {
        about(card, node, progress);
        needs(card, node, progress);
    }
    side::step(card, progress);
}
