//! Deeds of the kinds of world walked on: one per class of ground. They are read from the
//! record of each world the journey has walked on, so a journey saved before these deeds
//! existed is credited when its world loads.

use bevy::prelude::*;

use super::note;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::universe::{BodyId, PlanetClass, Universe};

/// Returns the deed a walk on a world of `class` proves. `home` says the world is the home
/// planet: an ocean or island world counts only away from home, which is one. A gas giant has
/// no ground to walk on.
pub fn class_deed(class: PlanetClass, home: bool) -> Option<Deed> {
    match class {
        PlanetClass::Desert => Some(Deed::Desert),
        PlanetClass::Ice => Some(Deed::Ice),
        PlanetClass::Barren => Some(Deed::Barren),
        PlanetClass::Lava => Some(Deed::Lava),
        PlanetClass::Ocean | PlanetClass::Island => (!home).then_some(Deed::Shore),
        PlanetClass::GasGiant => None,
    }
}

/// Marks the class of the world `body` of `universe` as walked on.
pub(super) fn classed(progress: &mut ResMut<Progress>, universe: &Universe, body: BodyId) {
    let class = universe.planet(body).record.class;
    if let Some(deed) = class_deed(class, body == universe.home()) {
        note(progress, deed, 1);
    }
}

/// Marks the class of every world the journey has walked on, once a world is loaded.
pub(super) fn revisit(universe: Option<Res<Universe>>, mut progress: ResMut<Progress>) {
    let Some(universe) = universe else {
        return;
    };
    let walked = progress.walked.clone();
    for body in walked {
        classed(&mut progress, &universe, body);
    }
}
