//! Keeping the open screen up to date: the picture, the card and the counts are drawn again
//! when the selection, the zoom or the journey changes, and the picture slides when it is
//! panned, without being drawn again.

use bevy::prelude::*;

use super::canvas::draw;
use super::{Pan, View, card, side};
use crate::journey::progress::Progress;
use crate::journey::tree;

/// Marks the middle of the frame of the picture: the picture hangs from it.
#[derive(Component)]
pub struct Middle;

/// Marks the picture, which slides under its frame.
#[derive(Component)]
pub struct Content;

/// Marks the card beside the picture.
#[derive(Component)]
pub struct Side;

/// Marks the line over the picture: the count of each branch, or the words of a first visit.
#[derive(Component)]
pub struct Tallies;

/// Marks the count of the whole tree in the heading.
#[derive(Component)]
pub struct Tally;

/// Returns where the picture hangs from the middle of its frame, in pixels, so that the point
/// `pan` of the picture at zoom 1 stands in that middle at `zoom`.
pub fn offset(pan: Vec2, zoom: f32) -> Vec2 {
    -(pan * zoom).round()
}

/// Run condition: the selection, the zoom or the journey changed since the last check. Both
/// are read every time, so a change of one never hides a change of the other until a later
/// frame, where it would draw the picture again for nothing.
pub(super) fn stale(view: Res<View>, progress: Res<Progress>) -> bool {
    view.is_changed() || progress.is_changed()
}

/// The parts of the page that are drawn again.
type Parts<'w, 's> = (
    Single<'w, 's, Entity, With<Middle>>,
    Single<'w, 's, Entity, With<Side>>,
    Single<'w, 's, Entity, With<Tallies>>,
);

/// Draws the picture, the card and the counts again.
pub(super) fn redraw(
    (progress, view, pan): (Res<Progress>, Res<View>, Res<Pan>),
    (middle, card, tallies): Parts,
    mut tally: Single<&mut Text, With<Tally>>,
    mut commands: Commands,
) {
    let at = offset(pan.0, view.factor());
    let hung = Node {
        position_type: PositionType::Absolute,
        left: px(at.x),
        top: px(at.y),
        ..default()
    };
    let mut middle = commands.entity(*middle);
    middle.despawn_children().with_children(|middle| {
        let mut content = middle.spawn((Content, hung));
        content.with_children(|content| draw(content, &progress, &view));
    });
    let mut card = commands.entity(*card);
    card.despawn_children()
        .with_children(|card| card::write(card, &progress, view.selected));
    let mut tallies = commands.entity(*tallies);
    tallies
        .despawn_children()
        .with_children(|tallies| side::tallies(tallies, &progress));
    let done = tree::nodes().filter(|node| progress.is_done(node.id));
    **tally = Text(format!("{} of {}", done.count(), tree::len()));
}

/// Slides the picture to where the pan puts it.
pub(super) fn slide(pan: Res<Pan>, view: Res<View>, mut content: Single<&mut Node, With<Content>>) {
    let at = offset(pan.0, view.factor());
    content.left = px(at.x);
    content.top = px(at.y);
}
