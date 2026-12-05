//! Animals that live in caves: animals like any other, each in the chamber of a streamed cave, on its
//! floor and inside its [`CaveBound`]. A cave is peopled once it is in the world, and its animals
//! despawn with it.

mod people;
#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_walk;
mod tune;

use std::f32::consts::TAU;

use bevy::prelude::*;

use self::tune::{ROAM_EVERY, ROAM_REACH, WALL_RISE};
use super::steer::Aim;
use crate::screens::playing;
use crate::universe::hash::{Rng, child};
use crate::world::caves::{CaveStream, Cavern};

/// Salt of the beats at which a cave animal heads to a new place.
const ROAM_KEY: u64 = 0x524F_414D;

/// Bounds an animal that lives in a cave to the floor of its chamber, in the flat frame it moves in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaveBound {
    /// Height of the floor over `center`, in metres.
    pub floor_y: f32,
    /// Rise of the floor in metres per metre along x and along z.
    pub tilt: Vec2,
    /// Middle of the place it roams, over the ground.
    pub center: Vec2,
    /// Metres from `center` it never goes past.
    pub radius: f32,
    /// Metres from the floor up to the roof of the chamber.
    pub height: f32,
}

impl CaveBound {
    /// Returns the height of the floor of the chamber under `at`.
    pub fn floor(&self, at: Vec2) -> f32 {
        self.floor_y + self.tilt.dot(at - self.center)
    }

    /// Returns the height of the ground under `at` as the mind of an animal of the chamber judges its
    /// way on: the floor within [`CaveBound::radius`] of the middle, rising [`WALL_RISE`] metres a
    /// metre past it, so ways past the radius close as at the foot of a wall.
    pub fn walled(&self, at: Vec2) -> f32 {
        let past = (at.distance(self.center) - self.radius).max(0.0);
        self.floor(at) + WALL_RISE * past
    }

    /// Returns the height of the roof of the chamber over `at`: [`CaveBound::height`] over its floor.
    pub fn roof(&self, at: Vec2) -> f32 {
        self.floor(at) + self.height
    }

    /// Returns `at` moved back within [`CaveBound::radius`] of the middle.
    pub fn hold(&self, at: Vec2) -> Vec2 {
        let off = at - self.center;
        self.center + off.clamp_length_max(self.radius.max(0.5))
    }

    /// Returns where the animal led by `key` heads at universe `time`: a place on the floor that it
    /// keeps for [`ROAM_EVERY`] seconds, each animal on its own beat, within [`ROAM_REACH`] of the
    /// radius.
    pub fn roam(&self, key: (u64, u8), time: f64) -> Aim {
        let own = child(key.0 ^ ROAM_KEY, u64::from(key.1));
        let beat = time / ROAM_EVERY + Rng::new(own).unit();
        let mut rng = Rng::new(child(own, beat.max(0.0).floor() as u64));
        let angle = rng.unit() as f32 * TAU;
        let metres = self.radius * ROAM_REACH * (rng.unit() as f32).sqrt();
        let at = self.center + Vec2::from_angle(angle) * metres;
        Aim {
            place: Vec3::new(at.x, self.floor(at), at.y),
            flow: Vec3::ZERO,
            excite: 0.0,
        }
    }
}

/// Returns the height of the ground under `at` for an animal bound to `cave`: the floor of its
/// chamber, or the ground `surface` gives for one that lives outside.
pub fn floor_or(cave: Option<&CaveBound>, at: Vec2, surface: impl Fn(Vec2) -> f32) -> f32 {
    cave.map_or_else(|| surface(at), |c| c.floor(at))
}

/// Returns the height of the ground under `at` an animal bound to `cave` judges its way on: the
/// walled floor of its chamber (see [`CaveBound::walled`]), or the ground `surface` gives for one that
/// lives outside.
pub fn walled_or(cave: Option<&CaveBound>, at: Vec2, surface: impl Fn(Vec2) -> f32) -> f32 {
    cave.map_or_else(|| surface(at), |c| c.walled(at))
}

/// Ties an animal to the cave it lives in, so it despawns with that cave.
#[derive(Component, Debug)]
#[relationship(relationship_target = Dwellers)]
pub struct InCave(pub Entity);

/// The animals living in a cave, despawned with it.
#[derive(Component, Debug)]
#[relationship_target(relationship = InCave, linked_spawn)]
pub struct Dwellers(Vec<Entity>);

/// Marks a cave whose animals were spawned, so it is peopled once.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Peopled;

/// Registers the peopling of the caves: in play on a living planet, while a cave waits for its
/// animals.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        people::people
            .after(CaveStream)
            .run_if(any_match_filter::<(With<Cavern>, Without<Peopled>)>)
            .run_if(resource_exists::<Assets<Mesh>>)
            .run_if(resource_exists::<Assets<StandardMaterial>>)
            .run_if(playing)
            .run_if(super::gate::living),
    );
}
