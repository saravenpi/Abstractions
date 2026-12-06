//! Impact sounds: blows by their kind and the matter they strike, guards, parries and dodges, the far
//! report of a gun and its reload, stone knapped, ground dug and wood chopped, and the ground under
//! big animals: their footfalls, their stomps, their runs and their spit.
//!
//! The game side reads the messages of [`crate::combat`], the knocks and swings of the pack, the
//! gunshots and explosions, the gun state, the attacks of the largest animals and [`Footfall`], and
//! turns each into a [`Strike`]: a recipe, the matter, the heft, the level, the size and a variant
//! that changes on every play. It goes out as a [`crate::audio::Sound`] with a reach that grows with the energy or
//! the mass, so a loud event carries farther, and the spatial path dulls it with distance.
//!
//! On the audio thread a [`Bank`] of its own voices lays the layers of the recipe over each other:
//! a transient, a body, a tail. Struck matter rings as a few modes whose decay its damping sets.
//!
//! The close shot of a gun, the whoosh of a held tool and the contact of a tool on wood or flesh
//! stay in [`crate::audio::hit`]: this module adds the layers that physics alone does not give. The
//! blows of mining of this robot sound here alone, see [`mining`].

mod arsenal;
mod bank;
mod bodies;
mod boss;
mod fight;
mod ground;
mod guns;
mod hurt;
mod kind;
mod layers;
mod mining;
mod pick;
mod rotor;
mod shield;
mod strike;
mod timber;
pub mod tune;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub use bank::Bank;
pub use ground::Footfall;
pub(super) use mining::{Mined, blows};
pub use strike::Strike;

#[cfg(test)]
pub(super) use kind::{Kind, Matter};
#[cfg(test)]
pub(super) use mining::{Stroke, hew};

use self::rotor::Rotor;
use super::Gunshot;
use super::cue::AudioCue;
use super::spatial::{Origin, Sound};
use crate::combat::{Evade, Hit, Swing};
use crate::condition::Shield;
use crate::craft::gun::GunState;
use crate::craft::pack::{Foraged, Hewn, Knocked};
use crate::effects::Quake;
use crate::fauna::BossMind;
use crate::world::trees::Felled;

/// Sends `strike` as a sound of the world, from `from`.
fn send(sounds: &mut MessageWriter<Sound>, strike: Strike, from: Origin) {
    sounds.write(Sound {
        cue: AudioCue::Strike(strike),
        from,
    });
}

/// Returns where a sound of `reach` at `at` starts, for a source the listener never holds, its
/// reach held under [`tune::REACH_MAX`].
fn far(at: Vec3, reach: f32) -> Origin {
    Origin::At(at, reach.min(tune::REACH_MAX))
}

/// Registers the messages the impact sounds read and the systems that play them, each run only
/// when there is something to play.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Hit>()
        .add_message::<Swing>()
        .add_message::<Evade>()
        .add_message::<Footfall>()
        .add_message::<Knocked>()
        .add_message::<Foraged>()
        .add_message::<Hewn>()
        .add_message::<Gunshot>()
        .add_message::<Quake>()
        .init_resource::<Rotor>()
        .add_plugins(mining::plugin)
        .add_systems(
            Update,
            (
                fight::hits.run_if(on_message::<Hit>),
                fight::swings.run_if(on_message::<Swing>),
                fight::evades.run_if(on_message::<Evade>),
                boss::bosses.run_if(any_with_component::<BossMind>),
                ground::footfalls.run_if(on_message::<Footfall>),
                ground::forages.run_if(on_message::<Foraged>),
                shield::shields.run_if(resource_exists_and_changed::<Shield>),
                timber::falls
                    .run_if(on_message::<Foraged>.and_then(resource_exists::<Felled>))
                    .after(crate::craft::pack::handle_chop),
                guns::shots.run_if(on_message::<Gunshot>),
                guns::reloads.run_if(resource_exists::<GunState>),
                guns::blasts.run_if(on_message::<Quake>),
            ),
        );
}
