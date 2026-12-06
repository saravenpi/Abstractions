//! The modes of a dig with a pick or a hammer. Freeform opens the pit nearest the blow, as bare
//! hands do. Block takes out the 1 m block behind the face struck, on a grid, for clean floors,
//! walls, stairs and rooms. Level sets the ground to one height: the first blow locks the height
//! aimed at, and each later blow carves what stands above it and fills what lies under it with
//! stone from the pack. One key steps through the modes; the wheel stays with the hotbar. A block
//! or a level cut takes the work of every cell it removes, each by its own stone, see [`Gauge`].
//!
//! [`Digging`] is a resource beside [`Held`] and not a field of it: the held tool is written again
//! from the pack each time the pack changes, and bare hands hold nothing a mode could live on.

mod fill;
mod gauge;
mod ghost;
mod pit;
mod shape;
mod sight;
mod survey;
mod target;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cut;
#[cfg(test)]
mod tests_shown;

use bevy::math::DVec3;
use bevy::prelude::*;

pub(crate) use self::gauge::{Gauge, Work};
pub use self::pit::{Dent, pit};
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

    /// Returns what a blow of `mode` at planet position `pos` works on, on a planet of leaf level
    /// and sea level radius `scale`: the column of a level dig on its locked height, or nothing
    /// before a blow locked it; else the block the crosshair rests on, or the one under the blow.
    pub fn aimed(&self, mode: DigMode, pos: DVec3, scale: (u8, f64)) -> Option<Target> {
        let under = || block_target(pos, pos.normalize_or(DVec3::Y), scale);
        match (mode, self.level) {
            (DigMode::Level, None) => None,
            (DigMode::Level, Some(height)) => Some(level_target(pos, height, scale)),
            _ => Some(self.aim.unwrap_or_else(under)),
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
