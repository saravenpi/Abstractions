//! Flecks: drops of blood and spit, sparks, specks of dust and chunks of rock thrown by a blow. Each is
//! a real body that flies under the gravity of the planet and the drag of its air, and a fleck that
//! lands says where, so the owner of the fleck can lay a mark there. A drop of blood is drawn stretched
//! along its flight; a chunk is one of a few irregular chips that tumbles, bounces once, slides down a
//! slope steeper than its friction angle and rests, then fades. A spark, and a drop or a speck nobody
//! waits to hear land, is handed to the soft sheet as a streak instead ([`streak`]).
//!
//! The pool is fixed: `SLOTS` entities made once, sharing a few meshes, with one material per colour.
//! A new fleck takes a free slot, or the oldest live one, so the pool never grows and nothing
//! allocates per frame.

mod floor;
mod fly;
mod pool;
mod rest;
mod streak;
mod tune;
mod wall;

#[cfg(test)]
mod tests_chip;
#[cfg(test)]
mod tests_dug;
#[cfg(test)]
mod tests_fleck;
#[cfg(test)]
mod tests_land;
#[cfg(test)]
mod tests_wall;

use bevy::prelude::*;

pub use pool::{SLOTS, chip};

use crate::screens::{Screen, playing};

/// A fleck to throw. Send it and the pool takes a slot for it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Fling {
    /// Where it starts, in render space.
    pub at: Vec3,
    /// Its velocity, in metres per second in render space.
    pub velocity: Vec3,
    /// Radius of the sphere, in metres.
    pub radius: f32,
    /// Linear RGB colour.
    pub colour: [f32; 3],
    /// True for a wet fleck, which shines.
    pub wet: bool,
    /// Whatever the thrower wants back when it lands: the species of a drop of blood.
    pub tag: Option<u16>,
    /// A point of the ground under the throw and the unit up of that ground, in render space. When it
    /// lies under the terrain, as the floor of a cave does, the fleck lands on that plane; else, and
    /// with none, on the terrain.
    pub ground: Option<(Vec3, Vec3)>,
}

/// A fleck that landed on the ground, for the one who threw it to read.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Landed {
    /// Where it landed, in render space: the point of the ground or floor under its middle.
    pub at: Vec3,
    /// Radius of the sphere it was, in metres.
    pub radius: f32,
    /// What the thrower tagged it with.
    pub tag: Option<u16>,
    /// Unit direction it was flying in when it landed.
    pub heading: Vec3,
}

/// Registers the fleck pool and its systems.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Fling>()
        .add_message::<Landed>()
        .init_resource::<pool::Flecks>()
        .add_systems(OnEnter(Screen::Gameplay), pool::spawn)
        .add_systems(
            Update,
            (
                fly::fling.run_if(on_message::<Fling>),
                fly::fly.run_if(pool::flying),
            )
                .chain()
                .run_if(playing),
        );
}
