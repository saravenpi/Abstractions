//! Movesets: what each weapon family does with a click, a held click, a click at a run and a click
//! in the air, and how long each move takes.
//!
//! A family has a string of three light blows, a heavy blow wound up by holding the button for
//! [`tune::HOLD`], a running blow and a plunge. Each move is a way through the paths of
//! [`super::path::Path`] and a row of seconds from [`tune`]. A weapon names its family by a
//! moveset id, see [`Family::id`]; a tool with no id takes the family its shape reads as.

mod aim;
pub mod beats;
mod bow;
mod combo;
pub mod ranged;
mod sets;
mod timing;
pub mod tune;

#[cfg(test)]
mod stage;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_bow;
#[cfg(test)]
mod tests_combo;
#[cfg(test)]
mod tests_heavy;
#[cfg(test)]
mod tests_pace;
#[cfg(test)]
mod tests_ranged;

pub use aim::{Aimed, aim, aiming};
pub use combo::{Chain, Context, advance};
pub use sets::{Move, Way, moveset};
pub use timing::{coiled, path, swing_phase, timed};

use bevy::prelude::*;

use super::super::AvatarSet;
use super::held::{Held, Style};
use super::layer::lay;
use crate::craft::build::{Hands, Intent};
use crate::screens::playing;

/// Registers the arms on ranged weapons, laid after the strike layer and before the body is posed.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        aim.run_if(aiming)
            .after(lay)
            .before(AvatarSet::Animate)
            .run_if(playing),
    );
}

/// A weapon family, by its moveset id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// Moveset 1.
    Knife,
    /// Moveset 2.
    Sword,
    /// Moveset 3.
    Greatsword,
    /// Moveset 4.
    Spear,
    /// Moveset 5.
    Axe,
    /// Moveset 6, the maul too.
    Hammer,
    /// Moveset 7.
    Twin,
    /// Moveset 8.
    Sidearm,
    /// Moveset 9, the burst gun too.
    Rifle,
    /// Moveset 10.
    Shotgun,
    /// Moveset 11.
    Beam,
    /// Moveset 12.
    Launcher,
    /// Moveset 13.
    Bow,
}

/// What a move of a string is, in the order of the rows of [`tune`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// The first light blow.
    #[default]
    Light1,
    /// The second light blow, chained from the first.
    Light2,
    /// The third light blow, the finisher of the string.
    Light3,
    /// A blow wound up by holding the button.
    Heavy,
    /// A blow started at a run.
    Running,
    /// A blow started in the air, down onto what is below.
    Plunge,
}

impl Kind {
    /// Every kind, in the order of the rows.
    pub const ALL: [Kind; 6] = [
        Kind::Light1,
        Kind::Light2,
        Kind::Light3,
        Kind::Heavy,
        Kind::Running,
        Kind::Plunge,
    ];

    /// Returns true for a blow of the light string, which a held button turns heavy.
    pub fn light(self) -> bool {
        matches!(self, Kind::Light1 | Kind::Light2 | Kind::Light3)
    }

    /// Returns the motion value of the kind, from [`tune::MOTION`]: the factor its blow multiplies
    /// the energy of the build by.
    pub fn motion(self) -> f32 {
        tune::MOTION[self as usize]
    }

    /// Returns the kind a click inside the chain window of this one starts.
    pub fn after(self) -> Kind {
        match self {
            Kind::Light1 => Kind::Light2,
            Kind::Light2 | Kind::Running => Kind::Light3,
            Kind::Light3 | Kind::Heavy | Kind::Plunge => Kind::Light1,
        }
    }
}

impl Family {
    /// Every family, in the order of their ids from 1.
    pub const ALL: [Family; 13] = [
        Family::Knife,
        Family::Sword,
        Family::Greatsword,
        Family::Spear,
        Family::Axe,
        Family::Hammer,
        Family::Twin,
        Family::Sidearm,
        Family::Rifle,
        Family::Shotgun,
        Family::Beam,
        Family::Launcher,
        Family::Bow,
    ];

    /// Returns the moveset id of the family, 1 to 13. Zero means no id: the shape chooses.
    pub fn id(self) -> u16 {
        self as u16 + 1
    }

    /// Returns the family of a moveset id, or nothing for 0 and an unknown id.
    pub fn of_id(id: u16) -> Option<Family> {
        Family::ALL.get(usize::from(id).checked_sub(1)?).copied()
    }

    /// Returns true for a family that shoots rather than swings.
    pub fn ranged(self) -> bool {
        self as usize >= Family::Sidearm as usize
    }

    /// Returns the family the weapon catalogue names for `held`, or else the one it reads as by its
    /// shape: a short point or edge is a knife,
    /// a long point a spear, a heavy head an axe when it is an edge and a hammer otherwise, a pick
    /// too, a long edge in two hands a greatsword, and any other edge a sword.
    pub fn of_shape(held: &Held) -> Family {
        if let Some(named) = Family::of_id(u16::from(held.moveset())) {
            return named;
        }
        let length = held.build.shaft.length;
        let two = held.build.hands == Hands::Two;
        match held.style {
            _ if length < 0.45 => Family::Knife,
            Style::Thrust => Family::Spear,
            Style::Chop if held.recipe.design.intent != Intent::Cut => Family::Hammer,
            Style::Chop => Family::Axe,
            Style::Slash if two && length >= 1.1 => Family::Greatsword,
            Style::Slash => Family::Sword,
        }
    }
}
