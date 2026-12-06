//! Why the robot fell, in words: the last blow that got through to it, and who struck it.

use bevy::prelude::*;

use crate::avatar::Own;
use crate::combat::{Blow, Hit};
use crate::fauna::Beast;
use crate::life::Species;
use crate::world::Terrain;

/// What struck the last blow that got through to the robot of this machine.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Cause {
    /// Nothing is known of it.
    #[default]
    Unknown,
    /// An animal, by the name of its species.
    Animal(String),
    /// Another robot: only robots shoot.
    Robot,
    /// A blast with nobody behind it: a shell or a grenade.
    Blast,
    /// A blow with nobody behind it, as the tread or the roar of a boss.
    Crushed,
}

impl Cause {
    /// Returns the line that says why the robot fell.
    pub fn words(&self) -> String {
        match self {
            Cause::Unknown => "It took one blow too many".to_string(),
            Cause::Animal(name) => format!("Killed by a {name}"),
            Cause::Robot => "Killed by another robot".to_string(),
            Cause::Blast => "Caught in a blast".to_string(),
            Cause::Crushed => "Crushed".to_string(),
        }
    }
}

/// The last blow that got through to the robot of this machine, kept until the next one.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub struct LastBlow(pub Cause);

/// Returns the name of the species of `beast` on the planet of `terrain`.
fn species<'a>(terrain: Option<&'a Terrain>, beast: &Beast) -> Option<&'a Species> {
    let life = terrain?.globe().life()?;
    life.species.get(usize::from(beast.index))
}

/// Keeps the cause of every blow that got through to the robot of this machine.
pub fn record(
    mut hits: MessageReader<Hit>,
    own: Own,
    (beasts, terrain): (Query<&Beast>, Option<Res<Terrain>>),
    mut last: ResMut<LastBlow>,
) {
    let body = own.body().map(|(_, body)| body);
    for hit in hits
        .read()
        .filter(|hit| Some(hit.on) == body && !hit.guarded)
    {
        let named = beasts.get(hit.by).ok().map(|beast| {
            let name = species(terrain.as_deref(), beast).map(|s| s.name.clone());
            Cause::Animal(name.unwrap_or_else(|| "creature".to_string()))
        });
        last.0 = match named {
            Some(cause) => cause,
            None if hit.blow == Blow::Shot => Cause::Robot,
            None if hit.blow == Blow::Blast => Cause::Blast,
            None => Cause::Crushed,
        };
    }
}
