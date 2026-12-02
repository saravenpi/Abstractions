//! Signs of life as drawn and heard: tracks, droppings, grazed patches, dens and bones on the ground
//! around the local robot, and the calls of the animals near it.
//!
//! Once a second the lay reads the signs of `crate::life::signs` within [`tune::RADIUS`] of the robot
//! from its own `life::herd::Watch`, which can look back along the herds' paths, and writes them into
//! one flat mesh of fixed size. A few times a second the hearing sends the calls of the herds and
//! hunts in earshot to the audio as positioned cues, and keeps them for the singing, which moves the
//! bodies that call each frame before the walk poses them. None runs off a living planet.

mod hear;
mod lay;
mod pain;
mod paint;
mod shapes;
mod sing;
#[cfg(test)]
mod stage;
#[cfg(test)]
mod tests_hear;
#[cfg(test)]
mod tests_lay;
#[cfg(test)]
mod tests_pain;
#[cfg(test)]
mod tests_sing;
mod trail;
pub mod tune;

use std::time::Duration;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::gate;
use super::roll::Rolling;
use crate::combat::{Hit, Swing};
use crate::life::herd::Watch;
use crate::life::signs::Sign;
use crate::screens::playing;

pub(super) use sing::{Sung, sing, sounding};

/// The signs around the local robot: the watch they are read from, the last signs read, and the
/// entity and mesh that draw them.
#[derive(Resource, Default)]
pub struct Trail {
    /// The watch, once rolled.
    watch: Option<Watch>,
    /// The watch being rolled, once the old one is stale.
    rolling: Option<Rolling>,
    /// Seed of the globe, unit direction and universe time the watch was rolled for.
    rolled: (u64, DVec3, f64),
    /// The signs read at the last lay, nearest first.
    pub signs: Vec<Sign>,
    /// The entity that draws them and its mesh, once spawned.
    pub drawn: Option<(Entity, Handle<Mesh>)>,
}

/// Registers the signs: their forgetting when the planet under the anchor changes, then, on a living
/// planet in play, the lay once a second, the hearing a few times a second, and the cries of pain
/// and of attack as blows land and attacks wind up.
pub(super) fn plugin(app: &mut App) {
    let lay = lay::lay.run_if(on_timer(Duration::from_secs_f32(tune::LAY)));
    let hear = hear::hear.run_if(on_timer(Duration::from_secs_f32(tune::HEAR)));
    let cries = (
        pain::pain.run_if(on_message::<Hit>),
        pain::bark.run_if(on_message::<Swing>),
    );
    app.init_resource::<Trail>()
        .init_resource::<Sung>()
        .add_message::<Hit>()
        .add_message::<Swing>()
        .add_systems(
            Update,
            (
                lay::forget.run_if(gate::moved),
                (lay, hear).run_if(playing).run_if(gate::living),
            )
                .chain()
                .after(crate::effects::Sight),
        )
        .add_systems(Update, cries.chain().run_if(playing).run_if(gate::living));
}
