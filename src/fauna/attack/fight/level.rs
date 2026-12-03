//! How hard the fights of this player are, from the "Combat" setting: the grit that stretches every
//! wind-up and wait, and the level that sets the minds of the animals (see [`super::tune::DIALS`]).

use bevy::prelude::*;

use super::brain::read::Read;
use super::tune::{DIALS, Dial, GRIT};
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

/// The level of the "Combat" setting the animals this machine steers fight by: 0 Relaxed, 1 Normal,
/// 2 Hard.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level(pub usize);

impl Default for Level {
    fn default() -> Self {
        Self(1)
    }
}

impl Level {
    /// Returns what the level asks of the minds of the animals.
    pub fn dial(self) -> Dial {
        DIALS[self.0.min(DIALS.len() - 1)]
    }
}

/// Sets the grit and the level of fights from the "Combat" setting whenever the settings change, and
/// readies what the animals read of the player. It holds for the animals this machine steers: in a
/// session each animal fights by the setting of its steering machine (see [`Combat`]).
pub fn follow(settings: Res<Persistent<Settings>>, mut grit: ResMut<Grit>, mut commands: Commands) {
    let level = Combat::ALL
        .iter()
        .position(|step| *step == settings.gameplay.combat)
        .unwrap_or(1);
    grit.set_if_neq(Grit::of(level));
    commands.insert_resource_if_neq(Level(level));
    commands.init_resource::<Read>();
}
