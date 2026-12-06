//! Mining heard: every blow of the robot on a rock or on the face of the ground sounds once, in the
//! voice of what it struck, and as loud as the pick is good. A blow that cracks chips or digs and
//! creaks with the stage of the crack; the blow that breaks splits and its debris settles; a blow
//! refused clanks; bare hands scoop; a piece taken into the pack ticks. Each play takes a new seed,
//! so no blow sounds as the one before it.
//!
//! The game also sends the ring of the tool for these blows as a [`crate::audio::Impact`]. The
//! places this robot struck lately are kept in [`Mined`], and [`crate::audio::hit`] leaves the
//! impacts there to these sounds; the blows of other players, which only reach this machine as
//! impacts, still ring as before.

mod play;
mod sound;
pub mod tune;

use bevy::prelude::*;

pub use play::blows;
#[cfg(test)]
pub use sound::{Stroke, class, hew, level, matter, pickup, refused};

use self::tune::{KEEP, NEAR, SPOTS};
use crate::audio::Impact;
use crate::craft::Burden;
use crate::craft::pack::{Foraged, Hewn, Knocked};

/// What a blow of this robot struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Struck {
    /// A rock; `node` is true for a mineral node of a cave or a crystal that carries its own ore.
    Rock {
        /// True for a node.
        node: bool,
    },
    /// A face of the ground.
    Face,
}

/// The places this robot struck lately, newest over oldest: where, at which second of the clock,
/// and what.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Mined {
    /// The places noted.
    spots: [Option<(Vec3, f32, Struck)>; SPOTS],
    /// The slot the next place takes.
    next: usize,
}

impl Mined {
    /// Notes a blow at `at`, in render space, that struck `struck` at `now` seconds, over the oldest
    /// place noted.
    pub fn mark(&mut self, at: Vec3, now: f32, struck: Struck) {
        self.spots[self.next % SPOTS] = Some((at, now, struck));
        self.next = (self.next + 1) % SPOTS;
    }

    /// Returns what the latest blow noted within [`NEAR`] of `at` and [`KEEP`] seconds of `now`
    /// struck, or nothing when this robot struck no such place.
    pub fn near(&self, at: Vec3, now: f32) -> Option<Struck> {
        self.spots
            .iter()
            .flatten()
            .filter(|(spot, when, _)| now - when <= KEEP && spot.distance(at) <= NEAR)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(_, _, struck)| *struck)
    }
}

/// Registers the places struck and the systems that play mining, each run only when there is
/// something to play. The refused digs are read once the blows have noted where they landed.
pub(super) fn plugin(app: &mut App) {
    let struck = on_message::<Knocked>
        .or_else(on_message::<Foraged>)
        .or_else(on_message::<Hewn>);
    app.init_resource::<Mined>()
        .add_message::<Impact>()
        .add_systems(
            Update,
            (
                play::blows
                    .run_if(struck)
                    .after(crate::craft::pack::handle_dig),
                play::refusals
                    .run_if(on_message::<Impact>)
                    .after(play::blows),
                play::pickups.run_if(resource_exists_and_changed::<Burden>),
            ),
        );
}
