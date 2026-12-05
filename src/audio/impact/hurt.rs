//! The hurt sound of the robot of this machine: a blow that took some of its health is heard as
//! its own plate and servos, not as the blow on any robot. It is louder the more the blow took,
//! muffled and heavier for a heavy blow or a big loss, and a burst of blows sounds once.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::strike::Strike;
use crate::avatar::Own;
use crate::combat::{Hit, Weight};
use crate::condition::Condition;

/// Least seconds between two hurt sounds: the blows of a burst sound as one.
pub const GAP: f64 = 0.12;

/// Level of the hurt sound of a blow that took almost nothing, from 0 to 1.
pub const SOFTEST: f32 = 0.45;

/// Share of the integrity a blow takes for its hurt sound to play at full level, from 0 to 1.
pub const LOUDEST: f32 = 0.08;

/// Share of the integrity a blow takes for it to be heard muffled and heavy, whatever its weight.
pub const HARD: f32 = 0.05;

/// What the hurt sound remembers: the integrity it last read and when it last played.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Felt {
    /// Integrity of the robot when last read.
    whole: f32,
    /// Seconds of the clock when the hurt sound last played.
    last: f64,
}

impl Default for Felt {
    /// A whole robot that has not been hurt yet.
    fn default() -> Self {
        Self {
            whole: 1.0,
            last: f64::NEG_INFINITY,
        }
    }
}

/// Returns the hurt sound of `hit`, which took `lost` of the integrity.
pub fn sound(hit: &Hit, lost: f32) -> Strike {
    let hard = hit.weight != Weight::Light || lost >= HARD;
    let kind = [Kind::Hurt, Kind::Wrecked][usize::from(hard)];
    let level = (SOFTEST + (1.0 - SOFTEST) * lost / LOUDEST).min(1.0);
    Strike::of(kind, Matter::Robot, level)
}

/// The robot of this machine as its hurt sound reads it.
#[derive(SystemParam)]
pub struct Hurting<'w, 's> {
    /// The body of the robot of this machine.
    own: Own<'w, 's>,
    /// Its health.
    condition: Res<'w, Condition>,
    /// The clock of the game.
    time: Res<'w, Time>,
    /// What it remembers.
    felt: Local<'s, Felt>,
}

impl Hurting<'_, '_> {
    /// Reads what the blows of this frame took from the robot, before its hits are heard.
    pub fn read(&mut self) -> f32 {
        let now = self.condition.integrity();
        let lost = (self.felt.whole - now).max(0.0);
        self.felt.whole = now;
        lost
    }

    /// Returns whether `hit` landed on the robot of this machine and took some of its health.
    pub fn mine(&self, hit: &Hit, lost: f32) -> bool {
        let body = self.own.body().map(|(_, body)| body);
        Some(hit.on) == body && !hit.guarded && lost > 0.0
    }

    /// Returns the hurt sound of `hit`, which took `lost`, or nothing within [`GAP`] of the last.
    pub fn sound(&mut self, hit: &Hit, lost: f32) -> Option<Strike> {
        let now = self.time.elapsed_secs_f64();
        if now - self.felt.last < GAP {
            return None;
        }
        self.felt.last = now;
        Some(sound(hit, lost))
    }
}
