//! The modes of a dig with a pick or a hammer. Freeform carves round holes, as bare hands do. Block
//! takes out the 1 m block behind the face struck, on a grid, for clean floors, walls, stairs and
//! rooms. Level sets the ground to one height: the first blow locks the height aimed at, and each
//! later blow carves what stands above it and fills what lies under it with stone from the pack. One
//! key steps through the modes; the wheel stays with the hotbar.
//!
//! [`Digging`] is a resource beside [`Held`] and not a field of it: the held tool is written again
//! from the pack each time the pack changes, and bare hands hold nothing a mode could live on.

mod fill;
mod ghost;
mod shape;
mod sight;
mod survey;
mod target;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_shown;

use bevy::prelude::*;

pub(crate) use self::shape::Shaping;
pub(super) use self::shape::thud;
pub use self::target::{Target, block_target, level_height, level_target};
use super::tier::{Breaker, breaker};
use crate::craft::wield::Held;
use crate::screens::{Screen, in_control};
use crate::settings::{Persistent, Settings};
use crate::space::on_foot;

/// How a pick or a hammer digs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DigMode {
    /// A round hole where the blow lands.
    #[default]
    Free,
    /// The 1 m block behind the face struck.
    Block,
    /// The ground set to the locked height.
    Level,
}

impl DigMode {
    /// Returns the mode the key steps to from this one.
    pub fn next(self) -> Self {
        match self {
            DigMode::Free => DigMode::Block,
            DigMode::Block => DigMode::Level,
            DigMode::Level => DigMode::Free,
        }
    }

    /// Returns the name of the mode, as the HUD writes it.
    pub fn name(self) -> &'static str {
        match self {
            DigMode::Free => "freeform",
            DigMode::Block => "block",
            DigMode::Level => "level",
        }
    }
}

/// How the robot digs: the mode chosen, the height a level dig is locked at and what a shaped dig
/// is aimed at now.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Digging {
    /// The mode the key chose.
    pub mode: DigMode,
    /// The height a level dig is locked at, in lattice cells above sea level, once a blow locked it.
    pub level: Option<i32>,
    /// What a block or level dig is aimed at, while the crosshair rests on ground.
    pub aim: Option<Target>,
}

impl Digging {
    /// Returns the mode `held` digs in: the chosen one for a pick or a hammer, freeform for bare
    /// hands and every other tool.
    pub fn of(&self, held: &Held) -> DigMode {
        match breaker(held) {
            Breaker::Pick | Breaker::Hammer => self.mode,
            Breaker::Hands | Breaker::Other => DigMode::Free,
        }
    }

    /// Steps to the next mode, and forgets the locked height and the aim of the mode left.
    pub fn cycle(&mut self) {
        *self = Digging {
            mode: self.mode.next(),
            ..default()
        };
    }

    /// Returns the blows a face takes in `mode` when its stone takes `need`, and whether the last
    /// of them digs: a level blow acts at once, and the first one only locks the height.
    pub fn judged(&self, mode: DigMode, need: u8) -> (u8, bool) {
        match mode {
            DigMode::Level => (1, self.level.is_some()),
            DigMode::Free | DigMode::Block => (need, true),
        }
    }
}

/// Steps the mode when the key goes down with a pick or a hammer in hand.
fn step(
    (input, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    held: Res<Held>,
    mut digging: ResMut<Digging>,
) {
    let tooled = matches!(breaker(&held), Breaker::Pick | Breaker::Hammer);
    if tooled && input.just_pressed(settings.controls.keys.dig_mode) {
        digging.cycle();
    }
}

/// Forgets the locked height and the aim when the held tool changes or the world is left.
fn unlock(mut digging: ResMut<Digging>) {
    if digging.level.is_some() || digging.aim.is_some() {
        (digging.level, digging.aim) = (None, None);
    }
}

/// Registers the mode, its key, the aim of a shaped dig and its preview.
pub(crate) fn plugin(app: &mut App) {
    let afoot = || in_control.and_then(on_foot);
    app.init_resource::<Digging>()
        .add_systems(OnExit(Screen::Gameplay), unlock)
        .add_systems(
            Update,
            (
                step.run_if(afoot()),
                unlock.run_if(resource_changed::<Held>),
                sight::sight.run_if(afoot().and_then(sight::shaping)),
                sight::rest.run_if(not(afoot()).and_then(sight::aimed)),
                ghost::show.run_if(ghost::wanted),
            )
                .chain(),
        );
}
