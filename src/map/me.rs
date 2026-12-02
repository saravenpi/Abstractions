//! Where the player is on a planet, for the map: the planet and the point of it in metres from
//! its centre, in the frame that turns with it. Seated, that is the ship. In orbit the point is
//! over the ground, turned with the streamed planet below.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use crate::player::Player;
use crate::ship::Ship;
use crate::space::{Anchor, Clock, Frame, Location, Travel};
use crate::universe::{BodyId, Universe};
use crate::world::{Link, Planet};

/// Radii of a planet from its centre within which a player in orbit counts as over it, so the
/// map of that planet shows them. Farther out the planet is one ball among others.
const OVER: f64 = 10.0;

/// The streamed planet, the universe and its time, which turn a point of orbit onto the ground.
type Below<'w> = (
    Option<Res<'w, Planet>>,
    Option<Res<'w, Universe>>,
    Option<Res<'w, Clock>>,
);

/// What the place of the player is read from.
#[derive(SystemParam)]
pub struct Me<'w, 's> {
    /// The render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// Whether the player walks or sits in the ship.
    location: Option<Res<'w, Location>>,
    /// The ship.
    ships: Query<'w, 's, &'static Ship>,
    /// The body of the player.
    bodies: Query<'w, 's, &'static GlobalTransform, With<Player>>,
    /// The planet below, for a player in orbit.
    below: Below<'w>,
}

impl Me<'_, '_> {
    /// Returns the point of the player in the frame of `anchor`: the ship while seated in it,
    /// else the body.
    fn at(&self, anchor: &Anchor) -> Option<DVec3> {
        let seated = self.location.as_deref().map(|at| at.travel) == Some(Travel::InShip);
        let ship = self.ships.iter().find(|ship| ship.frame == anchor.frame);
        if let Some(ship) = ship.filter(|_| seated) {
            return Some(ship.pos);
        }
        let at = self.bodies.iter().next()?.translation();
        Some(anchor.to_frame(at))
    }

    /// Returns the planet the player is on and the point of it where the player is, or nothing
    /// in orbit, in space and on the legacy flat world.
    pub fn spot(&self) -> Option<(BodyId, DVec3)> {
        let anchor = self.anchor.as_deref().filter(|anchor| !anchor.flat)?;
        let Frame::Surface(body) = anchor.frame else {
            return None;
        };
        Some((body, self.at(anchor)?))
    }

    /// Returns what [`Me::spot`] returns on the ground, and in orbit the streamed planet below
    /// and the point of the player in its turning frame, within [`OVER`] radii of it.
    pub fn over(&self) -> Option<(BodyId, DVec3)> {
        if let Some(spot) = self.spot() {
            return Some(spot);
        }
        let anchor = self.anchor.as_deref().filter(|anchor| !anchor.flat)?;
        let (planet, universe, clock) = &self.below;
        let (planet, universe) = (planet.as_deref()?, universe.as_deref()?);
        let time = clock.as_deref().map_or(0.0, |clock| clock.seconds);
        let link = Link::between(anchor.frame, planet, universe, time)?;
        let at = link.to_planet(self.at(anchor)?);
        let near = at.length() < OVER * planet.globe.radius();
        near.then_some((planet.body, at))
    }
}

#[cfg(test)]
#[path = "me_tests.rs"]
mod tests;
