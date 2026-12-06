//! Crediting a world saved before the journey existed with what its file already proves: the
//! worlds walked on, the stars reached, the props that stand and the pins. What the pack, the
//! field guide and the pins prove is read by their own trackers, on every load.

use abstractions_net::chest::PlaceableKind;
use bevy::prelude::*;

use crate::computer::Atlas;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::saves::{ActiveWorld, Unsaved, WorldSave};

/// Raises each of `deeds` to 1.
fn mark(progress: &mut Progress, deeds: &[Deed]) {
    for deed in deeds {
        progress.raise(*deed, 1);
    }
}

/// Credits the travels `atlas` records: each world walked on, a flight to another body, and
/// another star. The home planet is the first one the atlas knows.
fn travelled(atlas: &Atlas, progress: &mut Progress) {
    let Some(home) = atlas.walked.first().or(atlas.bodies.first()).copied() else {
        return;
    };
    for body in &atlas.walked {
        progress.walk(*body, home);
    }
    if atlas.bodies.iter().any(|body| *body != home) {
        mark(progress, &[Deed::Boarded, Deed::Liftoff, Deed::Space]);
    }
    if atlas.systems.len() > 1 {
        mark(progress, &[Deed::Warp, Deed::Star]);
    }
}

/// Credits the props that stand in the world of `save`. The hold of a ship is not built.
fn built(save: &WorldSave, progress: &mut Progress) {
    for prop in &save.chests.props {
        let deed = match prop.kind {
            PlaceableKind::Chest => Deed::Chest,
            PlaceableKind::Torch => Deed::Torch,
            PlaceableKind::Workbench => Deed::Bench,
            PlaceableKind::Hold => continue,
        };
        progress.raise(deed, 1);
    }
}

/// Credits `progress` with what `save` proves. A world on a server, `remote`, is shared: its
/// atlas and its props are everyone's, so only what is this player's own counts there.
pub fn credit(save: &WorldSave, remote: bool, progress: &mut Progress) {
    if save.play_seconds > 0.0 {
        progress.raise(Deed::Woke, 1);
    }
    if !save.marks.is_empty() {
        progress.raise(Deed::Pin, 1);
    }
    if remote {
        return;
    }
    built(save, progress);
    if let Some(atlas) = &save.atlas {
        travelled(atlas, progress);
    }
}

/// Credits the world that was just loaded, when its file holds no journey yet.
pub(super) fn recount(
    active: Option<Res<ActiveWorld>>,
    unsaved: Option<Res<Unsaved>>,
    mut progress: ResMut<Progress>,
) {
    let Some(active) = active.filter(|active| active.0.save.journey.is_none()) else {
        return;
    };
    credit(&active.0.save, unsaved.is_some(), &mut progress);
}
