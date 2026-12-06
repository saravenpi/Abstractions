//! How animals fight, past the single attack: the moves each body makes ([`moves`]), the mind that
//! picks one by where the robot is and what the player does, holds it, feints and grows enraged
//! ([`brain`]), the turns a group shares so that only so many animals attack a robot at once while
//! the others circle ([`turns`], [`tokens`], [`seat`]), and the combos of the largest animal
//! ([`combo`], [`plan`]). The phases of each attack go out as [`crate::combat::Swing`] messages for
//! the animation, the effects and the sounds ([`beat`]). The "Combat" setting scales all of it
//! ([`level`]).

pub mod beat;
pub mod brain;
pub mod combo;
pub mod level;
pub mod moves;
pub mod plan;
pub mod seat;
#[cfg(test)]
mod tests_boss_combo;
#[cfg(test)]
mod tests_brain;
#[cfg(test)]
mod tests_combo;
#[cfg(test)]
mod tests_pack;
#[cfg(test)]
mod tests_score;
#[cfg(test)]
mod tests_tokens;
#[cfg(test)]
mod tests_track;
#[cfg(test)]
mod tests_turns;
#[cfg(test)]
mod tests_zone;
pub mod tokens;
pub mod tune;
pub mod turns;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use self::brain::read::{Read, Seen};
pub use self::level::{Grit, Level, follow};
use self::tune::{BOSS_FROUDE, Dial};
use crate::combat::Swing;
use crate::life::Species;
use crate::space::Clock;

/// Returns the top speed in metres per second of an animal of `species` under `gravity`: the speed its
/// kind runs at, or for the largest animal of a planet the gallop its long legs allow,
/// `sqrt(BOSS_FROUDE × gravity × height)`, when that is faster.
pub fn top(species: &Species, gravity: f32) -> f32 {
    let speed = species.history.speed;
    if !species.boss {
        return speed;
    }
    speed.max((BOSS_FROUDE * gravity.max(0.0) * species.body.height.max(0.0)).sqrt())
}

/// What the attacks tell and read of the fight: the swings they send, the grit and the level of the
/// player, what the animals have seen the player do, and the universe clock their delays are drawn
/// from.
#[derive(SystemParam)]
pub struct Rhythm<'w> {
    /// The phases of attacks, for the animation, the effects and the sounds.
    swings: MessageWriter<'w, Swing>,
    /// How hard the fights are.
    grit: Option<Res<'w, Grit>>,
    /// What the level asks of the minds of the animals.
    level: Option<Res<'w, Level>>,
    /// What the animals have seen the player do.
    read: Option<ResMut<'w, Read>>,
    /// Universe time, the same on every machine.
    clock: Option<Res<'w, Clock>>,
}

impl Rhythm<'_> {
    /// Returns the share every wind-up and every wait between two attacks takes.
    pub fn grit(&self) -> f32 {
        self.grit.as_deref().map_or(1.0, |grit| grit.0)
    }

    /// Returns what the level of the "Combat" setting asks of the minds of the animals: Normal when
    /// no setting was read yet.
    pub fn dial(&self) -> Dial {
        self.level.as_deref().copied().unwrap_or_default().dial()
    }

    /// Returns what the animals have seen the player do.
    pub fn read(&self) -> Read {
        self.read.as_deref().copied().unwrap_or_default()
    }

    /// Keeps what the animals saw of the player over a frame of `dt` seconds.
    pub fn note(&mut self, seen: Seen, dt: f32) {
        if let Some(read) = self.read.as_deref_mut() {
            read.note(seen, dt);
        }
    }

    /// Returns the universe time in seconds, 0 where there is no clock.
    pub fn now(&self) -> f64 {
        self.clock.as_deref().map_or(0.0, |clock| clock.seconds)
    }

    /// Sends `swing`, when there is one.
    pub fn tell(&mut self, swing: Option<Swing>) {
        if let Some(swing) = swing {
            self.swings.write(swing);
        }
    }
}
