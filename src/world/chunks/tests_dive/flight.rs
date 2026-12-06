//! The path of a dive: a focus that moves over the ground, turns, and changes its height over it.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use crate::space::Anchor;
use crate::world::{SpawnPoint, Terrain};

/// A flight: where the focus is over the ground, how high and how fast it goes.
#[derive(Debug, Clone, Copy)]
pub struct Flight {
    /// Unit direction from the planet centre to the focus.
    pub up: DVec3,
    /// Unit direction of travel, tangent to the sphere.
    pub heading: DVec3,
    /// Height in metres over the ground, or over the sea where the ground is under it.
    pub clearance: f64,
    /// Speed over the ground in metres per second.
    pub speed: f64,
    /// Turn in radians per second.
    pub turn: f64,
}

impl Flight {
    /// Returns the planet position of the focus over the ground of `terrain`.
    pub fn at(&self, terrain: &Terrain) -> DVec3 {
        let globe = terrain.globe();
        let ground = f64::from(globe.height(self.up).max(0.0));
        self.up * (globe.radius() + ground + self.clearance)
    }

    /// Moves the focus `dt` seconds along the ground and changes its height by `climb` metres.
    pub fn step(&mut self, terrain: &Terrain, dt: f64, climb: f64) {
        self.heading = DQuat::from_axis_angle(self.up, self.turn * dt) * self.heading;
        let angle = self.speed * dt / self.at(terrain).length();
        let roll = DQuat::from_axis_angle(self.up.cross(self.heading).normalize(), angle);
        self.up = (roll * self.up).normalize();
        self.heading = (roll * self.heading).normalize();
        self.clearance = (self.clearance + climb).max(1.0);
    }
}

/// Puts the focus of `app` where `flight` is.
pub fn place(app: &mut App, flight: &Flight) {
    let terrain = app.world().resource::<Terrain>().clone();
    let anchor = *app.world().resource::<Anchor>();
    let spawn = SpawnPoint(anchor.to_render(flight.at(&terrain)));
    app.world_mut().insert_resource(spawn);
}
