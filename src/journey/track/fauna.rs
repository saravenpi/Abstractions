//! Deeds of the animals: the species met, the field guide, the parts cut and a boss brought
//! down. A boss counts for every player who is there when it dies.

use bevy::prelude::*;

use super::note;
use crate::craft::harvest::Harvest;
use crate::fauna::BossSlain;
use crate::fauna::guide::Seen;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::life::{Guild, Life};
use crate::space::Location;
use crate::universe::Universe;
use crate::world::Terrain;

/// Returns how many animal species of `life` are in `seen`. Plants do not count: they are all
/// seen from the first step on a living planet.
pub fn met(life: &Life, seen: &Seen) -> u32 {
    let animal = |guild: Guild| guild != Guild::Producer;
    let known = life
        .species
        .iter()
        .filter(|species| animal(species.role.guild) && seen.has(species.id));
    known.count() as u32
}

/// Where the robot is and where home is.
type Whereabouts<'w> = (Option<Res<'w, Location>>, Option<Res<'w, Universe>>);

/// Raises the animals met on the planet underfoot, and marks one met away from home.
pub(super) fn animals(
    terrain: Option<Res<Terrain>>,
    seen: Res<Seen>,
    (location, universe): Whereabouts,
    mut progress: ResMut<Progress>,
) {
    let Some(life) = terrain
        .as_deref()
        .and_then(|terrain| terrain.globe().life())
    else {
        return;
    };
    let count = met(life, &seen);
    note(&mut progress, Deed::Animals, count);
    let away = location
        .zip(universe)
        .is_some_and(|(location, universe)| location.body != universe.home());
    if away && count > 0 {
        note(&mut progress, Deed::Alien, 1);
    }
}

/// Counts each part this player cuts off a dead animal.
pub(super) fn cuts(mut asked: MessageReader<Harvest>, mut progress: ResMut<Progress>) {
    let cut = asked.read().count() as u32;
    if cut > 0 {
        progress.add(Deed::Cuts, cut);
    }
}

/// Marks that a boss died.
pub(super) fn boss(mut slain: MessageReader<BossSlain>, mut progress: ResMut<Progress>) {
    if slain.read().count() > 0 {
        note(&mut progress, Deed::Boss, 1);
    }
}

/// Marks that the field guide was opened.
pub(super) fn guide(mut progress: ResMut<Progress>) {
    note(&mut progress, Deed::Guide, 1);
}
