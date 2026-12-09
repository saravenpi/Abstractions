//! Keeping the open screen up to date: every holder is filled again when the view, the journey
//! or the settings change. The list keeps its scroll, and its chosen row is brought into view.

use bevy::prelude::*;

use super::page::{Holder, Tally};
use super::{View, detail, foot, goal, shelf};
use crate::journey::progress::Progress;
use crate::journey::tree;
use crate::settings::{GuideHints, Persistent, Settings};

/// What the holders are filled from: the journey, the view, and whether the tracker shows.
type Seen<'a> = (&'a Progress, &'a View, bool);

/// Run condition: the view, the journey or the settings changed since the last check. All are
/// read every time, so a change of one never hides a change of another until a later frame.
pub(super) fn stale(
    view: Res<View>,
    progress: Res<Progress>,
    settings: Option<Res<Persistent<Settings>>>,
) -> bool {
    let set = settings.is_some_and(|settings| settings.is_changed());
    view.is_changed() | progress.is_changed() | set
}

/// Writes what `holder` shows of `seen` under `parent`.
pub fn fill(parent: &mut ChildSpawnerCommands, holder: Holder, seen: Seen<'_>) {
    let (progress, view, tracker) = seen;
    match holder {
        Holder::Goal => goal::write(parent, progress),
        Holder::Tabs => shelf::tabs(parent, view.list),
        Holder::List => shelf::list(parent, progress, view),
        Holder::Head => detail::head(parent, progress, view),
        Holder::Body => detail::body(parent, progress, view),
        Holder::Foot => foot::write(parent, progress, view, tracker),
    }
}

/// Fills every holder again, and writes the count of the tree in the heading.
pub(super) fn redraw(
    (progress, view): (Res<Progress>, Res<View>),
    settings: Option<Res<Persistent<Settings>>>,
    holders: Query<(Entity, &Holder)>,
    mut tally: Single<&mut Text, With<Tally>>,
    mut commands: Commands,
) {
    let tracker =
        settings.is_none_or(|settings| settings.gameplay.guide_hints != GuideHints::Never);
    for (entity, holder) in &holders {
        let seen = (&*progress, &*view, tracker);
        let mut held = commands.entity(entity);
        held.despawn_children()
            .with_children(|parent| fill(parent, *holder, seen));
    }
    let done = tree::nodes().filter(|node| progress.is_done(node.id));
    **tally = Text(format!("{} of {}", done.count(), tree::len()));
}
