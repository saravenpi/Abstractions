//! The rocks of the world that the robot can break up: a stable id for every rock prop, the set of
//! ids already taken, and the message that says one was.
//!
//! A rock is a big prop. Its id comes from the chunk it stands in and from where it stands, so it is
//! the same on every machine and every run for the same world. A rock that was quarried is drawn smaller when
//! its chunk is built, and one that is used up is left out, so it never comes back. The mass taken is
//! saved in the world file.

mod asteroid;
mod id;
mod lode;
mod look;
mod save;
#[cfg(test)]
pub mod stage;
mod stand;
mod stone;
mod taken;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_asteroid;
#[cfg(test)]
mod tests_look;
#[cfg(test)]
mod tests_minerals;
#[cfg(test)]
mod tests_veins;
mod tone;
pub mod tune;
mod veins;

use std::f32::consts::PI;

use bevy::prelude::*;

pub use self::asteroid::{asteroid_yield, asteroid_yields, mined_as};
pub use self::id::{id_of, is_rock, key, spare};
pub use self::lode::Lode;
pub use self::look::{Habit, Look};
pub use self::save::{load, store};
pub use self::stand::Stand;
pub use self::stone::{Mineral, mineral_of};
pub use self::taken::{Quarry, Taken};
pub use self::veins::{Vein, mined_vein, vein_mineral};
pub use super::propmesh::Plant;
use super::props::extent;
use crate::universe::BodyId;

/// The identity of one rock prop of a planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RockId(pub u64);

impl RockId {
    /// Returns the id as 16 hexadecimal digits, the form the world file keeps: a TOML integer holds
    /// only 63 bits.
    pub fn text(self) -> String {
        format!("{:016x}", self.0)
    }

    /// Returns the id written by [`RockId::text`], or nothing for any other text.
    pub fn parse(text: &str) -> Option<Self> {
        u64::from_str_radix(text, 16).ok().map(Self)
    }
}

/// One rock prop of a loaded chunk, in the frame of its chunk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rock {
    /// Its identity.
    pub id: RockId,
    /// Which rock it is.
    pub plant: Plant,
    /// Its scale.
    pub scale: f32,
    /// Where it meets the ground.
    pub at: Vec3,
    /// The middle of its collider.
    pub mid: Vec3,
    /// The share of its mass it had left when it was drawn, from 0 to 1.
    pub left: f32,
    /// The ore it yields when its look names no stone, as a cave mineral node does; nothing for a
    /// rock prop, whose stone is the one its plant shows.
    pub stone: Option<Mineral>,
}

impl Rock {
    /// Returns the stone a blow breaks off the rock: its own ore, or the stone its look shows, or
    /// nothing for a prop that gives no stone.
    pub fn stone(&self) -> Option<Mineral> {
        self.stone.or_else(|| mineral_of(self.plant))
    }

    /// Returns the most mass in kilograms the rock gives before it is gone: [`tune::NODE_MAX`] for a
    /// crystal or a mineral node, which carry their own ore, and [`tune::QUARRY_MAX`] for a rock prop.
    pub fn most(&self) -> f32 {
        if self.stone.is_some() {
            tune::NODE_MAX
        } else {
            tune::QUARRY_MAX
        }
    }

    /// Returns the mass in kilograms of the rock at the size it is drawn, when its stone weighs
    /// `density` kilograms per cubic metre. The rock fills the ellipsoid inscribed in its collider,
    /// which is a cylinder.
    pub fn mass(&self, density: f32) -> f32 {
        let [radius, height] = extent(self.plant, self.scale);
        2.0 / 3.0 * PI * radius * radius * height * density
    }
}

/// A robot broke a piece off a rock: the rock is smaller, or gone, for everyone who sees it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct RockTaken {
    /// The planet the rock stood on.
    pub planet: BodyId,
    /// The rock.
    pub id: RockId,
    /// The mass in kilograms this blow took off it.
    pub kilograms: f32,
}
