//! The radios of a star system in the frame of its star, once a frame: this player, the ships and
//! the base that may relay, and every body that may stand between. A speaker's way is then found
//! by [`super::path::path`].

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::link::Kit;
use super::path::{End, path};
use super::route::Scene;
use super::tune::MAST;
use crate::home::Base;
use crate::net::state::{Bodies, Place, Pose};
use crate::ship::Ship;
use crate::sim::PlayerId;
use crate::space::{Anchor, Clock, Placed, Travel};
use crate::universe::{StarId, Universe};

/// What the radio of the system works with.
#[derive(SystemParam)]
pub struct Sky<'w, 's> {
    /// The planets and moons of each star.
    bodies: ResMut<'w, Bodies>,
    /// The frame of the render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// Universe time.
    clock: Res<'w, Clock>,
    /// The universe the bodies come from.
    universe: Option<Res<'w, Universe>>,
    /// The home base, with its antennas.
    base: Option<Res<'w, Base>>,
    /// The ships of this machine.
    ships: Query<'w, 's, &'static Placed, With<Ship>>,
    /// The radius of each star met, in metres.
    suns: Local<'s, HashMap<StarId, f64>>,
}

/// The radios and the bodies of the star system of this player, in the frame of its star.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// The star.
    star: StarId,
    /// This player: in the ship it sits in, else in its suit.
    listener: End,
    /// The ships and the base that may relay a call.
    relays: Vec<End>,
    /// Every planet, moon and the star: centre and radius in metres.
    spheres: Vec<(DVec3, f64)>,
}

/// Returns a pose standing still at `pos`.
fn still(pos: DVec3) -> Pose {
    Pose {
        pos,
        vel: DVec3::ZERO,
        rot: Default::default(),
    }
}

impl Sky<'_, '_> {
    /// Returns `pos` in the place `from` in the frame of `star`.
    fn star_frame(&mut self, (pos, from): (DVec3, Place), star: StarId) -> Option<DVec3> {
        let time = self.clock.seconds;
        Some(
            self.bodies
                .convert(still(pos), from, Place::System(star), time)?
                .pos,
        )
    }

    /// Returns every planet, moon and the star of `star` at the time of the clock.
    fn spheres(&mut self, star: StarId, universe: &Universe) -> Vec<(DVec3, f64)> {
        let time = self.clock.seconds;
        let sun = *self
            .suns
            .entry(star)
            .or_insert_with(|| universe.system(star).star.radius);
        let planets = self.bodies.system(star).iter();
        let bodies = planets.map(|planet| (planet.position(time), planet.radius));
        bodies.chain([(DVec3::ZERO, sun)]).collect()
    }

    /// Returns the ships of `scene` and of this machine and the base, around `star`.
    fn relays(&mut self, scene: &Scene, star: StarId) -> Vec<End> {
        let anchor = self.anchor.as_deref().copied();
        let theirs = scene
            .remotes
            .ships
            .values()
            .filter(|ship| ship.frame.star() == star);
        let theirs: Vec<_> = theirs
            .map(|ship| (ship.latest.position, Place::from(ship.frame)))
            .collect();
        let ours: Vec<_> = self
            .ships
            .iter()
            .filter_map(|placed| Some((placed.pos, Place::from(anchor?.frame))))
            .collect();
        let base = self.base.as_deref().filter(|base| base.body.star == star);
        let mast = base.map(|base| (base.centre + base.up * MAST, Place::Surface(base.body)));
        let ships = theirs.into_iter().chain(ours);
        let mut ends: Vec<End> = ships
            .filter_map(|at| Some((self.star_frame(at, star)?, Kit::Ship)))
            .collect();
        ends.extend(mast.and_then(|at| Some((self.star_frame(at, star)?, Kit::Base))));
        ends
    }

    /// Returns the radios and bodies around this player, or nothing before the world is placed.
    pub fn chart(&mut self, scene: &Scene) -> Option<Chart> {
        let universe = *self.universe.as_deref()?;
        let (anchor, location) = (*self.anchor.as_deref()?, scene.location.as_deref()?);
        self.bodies.sync(&universe);
        let star = location.body.star;
        let here = (
            anchor.to_frame(scene.listener.at),
            Place::from(anchor.frame),
        );
        let kit = if location.travel == Travel::InShip {
            Kit::Ship
        } else {
            Kit::Suit
        };
        Some(Chart {
            star,
            listener: (self.star_frame(here, star)?, kit),
            relays: self.relays(scene, star),
            spheres: self.spheres(star, &universe),
        })
    }

    /// Returns the signal to noise ratio and the metres of the best radio way from `player` to
    /// this player on `chart`, or nothing when none keeps the voice.
    pub fn radio(&mut self, chart: &Chart, scene: &Scene, player: PlayerId) -> Option<(f64, f64)> {
        let (frame, at) = scene.remotes.whereabouts().find(|(id, _)| *id == player)?.1;
        if frame.star() != chart.star {
            return None;
        }
        let kit = if scene.remotes.ship_of(player).is_some() {
            Kit::Ship
        } else {
            Kit::Suit
        };
        let from = (self.star_frame((at, Place::from(frame)), chart.star)?, kit);
        path(from, chart.listener, &chart.relays, &chart.spheres)
    }
}
