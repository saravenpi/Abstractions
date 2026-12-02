//! Taking a dose: a round of poison, fire, sleep or shock that struck a part of an animal, here or
//! on another machine, leaves the ailment the tissue of that part takes of it. A boss takes half,
//! and a venomous animal no poison.

use bevy::prelude::*;

use super::Dosed;
use crate::avatar::strike::Hit;
use crate::combat::Ailing;
use crate::craft::gun::Load;
use crate::craft::gun::load::tissue::ailment;
use crate::fauna::{Beast, Dead};
use crate::life::{Reaction, Species};
use crate::world::Terrain;

/// The living animals a dose may ail.
type Ailable<'w, 's> = Query<'w, 's, (&'static Beast, Option<&'static mut Ailing>), Without<Dead>>;

/// Returns the ailment a round of `load` leaves in part `index` of an animal of `species`: none for
/// a part it does not have.
pub fn dose(species: &Species, index: usize, load: Load) -> Ailing {
    let part = species.body.parts.get(index);
    let Some(tissue) = part.and_then(|p| species.tissues.get(usize::from(p.tissue))) else {
        return Ailing::default();
    };
    let venomous = species
        .tissues
        .iter()
        .any(|t| t.reaction == Reaction::Venom);
    ailment(load, tissue.kind, (species.boss, venomous))
}

/// Adds `ail` to what `victim` already took this frame in `doses`.
fn keep(doses: &mut Vec<(Entity, Ailing)>, (victim, ail): (Entity, Ailing)) {
    if ail.over() {
        return;
    }
    match doses.iter_mut().find(|(held, _)| *held == victim) {
        Some((_, held)) => *held = held.with(ail),
        None => doses.push((victim, ail)),
    }
}

/// Gives each living animal struck this frame by a round of a status load, here or on another
/// machine, the ailment it leaves, on top of what it has: the longer timer of each.
pub fn take(
    mut commands: Commands,
    (mut hits, mut told): (MessageReader<Hit>, MessageReader<Dosed>),
    terrain: Res<Terrain>,
    mut beasts: Ailable,
    mut doses: Local<Vec<(Entity, Ailing)>>,
) {
    doses.clear();
    let Some(life) = terrain.globe().life() else {
        hits.clear();
        told.clear();
        return;
    };
    let here = hits.read().filter(|hit| hit.load.ails()).filter_map(|hit| {
        let (beast, _) = beasts.get(hit.victim).ok()?;
        let index = beast.parts.iter().position(|p| *p == Some(hit.part))?;
        Some((hit.victim, index, hit.load))
    });
    let there = told.read().map(|d| (d.victim, usize::from(d.part), d.load));
    for (victim, index, load) in here.chain(there) {
        let species = beasts
            .get(victim)
            .ok()
            .and_then(|(b, _)| life.species.get(usize::from(b.index)));
        if let Some(species) = species {
            keep(&mut doses, (victim, dose(species, index, load)));
        }
    }
    give(&mut commands, &mut beasts, &mut doses);
}

/// Gives each animal of `doses` its ailment, on top of what it has, and empties `doses`.
fn give(commands: &mut Commands, beasts: &mut Ailable, doses: &mut Vec<(Entity, Ailing)>) {
    for (victim, ail) in doses.drain(..) {
        match beasts.get_mut(victim) {
            Ok((_, Some(mut held))) => *held = held.with(ail),
            Ok((_, None)) => {
                commands.entity(victim).insert(ail);
            }
            Err(_) => {}
        }
    }
}
