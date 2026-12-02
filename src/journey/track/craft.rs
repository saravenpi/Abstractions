//! Deeds of building: a prop put on the ground, and the workshop of the home base.

use bevy::prelude::*;

use super::note;
use crate::craft::build::station::Station;
use crate::craft::chest::{Near, PropPlaced};
use crate::craft::matter::PlaceableKind;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;

/// Returns the deed of putting a prop of `kind` on the ground.
pub fn deed_of(kind: PlaceableKind) -> Deed {
    match kind {
        PlaceableKind::Chest => Deed::Chest,
        PlaceableKind::Torch => Deed::Torch,
        PlaceableKind::Workbench => Deed::Bench,
    }
}

/// Marks each prop this player put on the ground.
pub(super) fn placed(mut said: MessageReader<PropPlaced>, mut progress: ResMut<Progress>) {
    for PropPlaced(kind) in said.read() {
        note(&mut progress, deed_of(*kind), 1);
    }
}

/// Marks that the robot stands at the workshop of the home base.
pub(super) fn station(near: Res<Near>, mut progress: ResMut<Progress>) {
    if near.station == Some(Station::Workshop) {
        note(&mut progress, Deed::Workshop, 1);
    }
}
