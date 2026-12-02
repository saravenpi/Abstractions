//! Small life: the swarms, flutterers, glows, crawlers, skaters and carrion flies drawn around the
//! player, apart from the drawn animals and their cap.
//!
//! The planet is cut into cells of [`tune::CELL`] metres; each cell near the camera rolls from its
//! seed whether it holds a group and of which habit, as often as the place supports small life:
//! warmth, wetness, plants, height, the hour and the weather (see `clime`). The centre of a group
//! wanders on the shared clock, so players see the same groups at the same places; its members
//! move locally around it, scatter from the robot, circle lamps at night and visit flowers by day.
//! A group is one entity with one mesh rewritten in place: at most [`tune::GROUPS`] draw calls and
//! `GROUPS * MEMBERS * 2` triangles. Colours and sizes come from the planet's own small animals.

mod brood;
mod cells;
mod census;
mod clime;
mod draw;
mod fly;
mod habit;
mod home;
mod pool;
mod swarm;
mod tune;

use std::time::Duration;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use tune::CARRION;

use super::Sight;
use super::eye::grounded;
use crate::screens::{Screen, playing};

/// The carcasses with meat left near the player, for their flies: where each lies and since when.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Carrion {
    /// Unit direction in the frame of the planet and universe time of the death in seconds, of the
    /// first `len` entries.
    pub spots: [(DVec3, f64); CARRION],
    /// Entries in use.
    pub len: usize,
}

impl Default for Carrion {
    /// No carcass.
    fn default() -> Self {
        Self {
            spots: [(DVec3::ZERO, 0.0); CARRION],
            len: 0,
        }
    }
}

/// How loud the small life around the player is, from 0 (none) to 1: what the place supports out of
/// the rain, for the insect layer of the ambience.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Buzz(pub f32);

/// Registers small life: its pool, the census of the cells around the camera and the flight of the
/// groups drawn.
pub(super) fn plugin(app: &mut App) {
    let every = Duration::from_secs_f32(tune::CENSUS);
    app.init_resource::<Carrion>()
        .init_resource::<Buzz>()
        .init_resource::<brood::Brood>()
        .add_systems(Startup, pool::build)
        .add_systems(OnEnter(Screen::Gameplay), pool::spawn)
        .add_systems(
            Update,
            (
                census::census.run_if(on_timer(every)),
                fly::fly.run_if(fly::drawn).run_if(grounded),
            )
                .chain()
                .after(Sight)
                .run_if(playing),
        );
}
