//! How animals fight, past the single attack: the moves each body makes ([`moves`]), the turns a group
//! shares so that one animal attacks a robot at a time while the others circle ([`turns`]), and the
//! combos of the largest animal ([`combo`], [`plan`]). The phases of each attack go out as
//! [`crate::combat::Swing`] messages for the animation, the effects and the sounds ([`beat`]).

pub mod beat;
pub mod combo;
pub mod moves;
pub mod plan;
#[cfg(test)]
mod tests_combo;
#[cfg(test)]
mod tests_moves;
#[cfg(test)]
mod tests_turns;
pub mod tune;
pub mod turns;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use self::tune::{BOSS_FROUDE, GRIT};
use crate::combat::Swing;
use crate::life::Species;
use crate::settings::{Combat, Persistent, Settings};

/// How hard the fights of this player are, from the "Combat" setting: the share every wind-up and
/// every wait between two attacks takes. 1 is Normal, more is Relaxed, less is Hard.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Grit(pub f32);

impl Default for Grit {
    fn default() -> Self {
        Self(1.0)
    }
}

impl Grit {
    /// Returns the grit of `level` of the "Combat" setting: 0 Relaxed, 1 Normal, 2 Hard.
    pub fn of(level: usize) -> Self {
        Self(GRIT[level.min(GRIT.len() - 1)])
    }
}

/// Sets the grit of fights from the "Combat" setting whenever the settings change. It holds for the
/// animals this machine steers: in a session each animal fights by the setting of its steering
/// machine (see [`Combat`]).
pub fn follow(settings: Res<Persistent<Settings>>, mut grit: ResMut<Grit>) {
    let level = Combat::ALL
        .iter()
        .position(|step| *step == settings.gameplay.combat)
        .unwrap_or(1);
    grit.set_if_neq(Grit::of(level));
}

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

/// What the attacks tell and read of the fight: the swings they send, and the grit of the player.
#[derive(SystemParam)]
pub struct Rhythm<'w> {
    /// The phases of attacks, for the animation, the effects and the sounds.
    swings: MessageWriter<'w, Swing>,
    /// How hard the fights are.
    grit: Option<Res<'w, Grit>>,
}

impl Rhythm<'_> {
    /// Returns the share every wind-up and every wait between two attacks takes.
    pub fn grit(&self) -> f32 {
        self.grit.as_deref().map_or(1.0, |grit| grit.0)
    }

    /// Sends `swing`, when there is one.
    pub fn tell(&mut self, swing: Option<Swing>) {
        if let Some(swing) = swing {
            self.swings.write(swing);
        }
    }
}
