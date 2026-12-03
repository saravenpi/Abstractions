//! The one answer to "where is this marker": every reader of the markers asks a [`Resolver`].
//!
//! A [`MarkerPlace`] is given in one of three frames, and a reader wants it in one of three:
//!
//! - the anchor frame, the frame the world is drawn in this frame: the surface frame of the
//!   planet the player is on, turning with it, or the frame of a star, or of a galaxy. The
//!   compass and the marks over the world aim in it ([`Resolver::in_anchor`]).
//! - the turning frame of a planet, metres from its centre with +Y its spin axis: the minimap
//!   and the flat map of a planet draw in it ([`Resolver::on_body`], [`Resolver::on_ground`]).
//! - the universe, for the charts of systems and galaxies ([`Resolver::in_universe`]).
//!
//! The spin of a planet lies between its turning frame and the frame of its star. It is applied
//! in two places that share their maths: [`Resolver::link`] for the streamed planet, and
//! [`crate::computer::body_point`] for the universe, so the map and the HUD put a point of a
//! planet at the same place.

use bevy::math::DVec3;

use super::MarkerPlace;
use crate::computer::{body_point, ship_position};
use crate::space::{Frame, UniPos};
use crate::universe::{BodyId, Universe};
use crate::world::{Link, Planet, spin};

/// What the place of a marker is worked out against. A reader fills in what it has: a part left
/// out only costs the answers that need it.
#[derive(Clone, Copy)]
pub struct Resolver<'a> {
    /// The frame of the anchor, or nothing before the world has one. Without it only places
    /// given on a body resolve, and only onto that body.
    pub frame: Option<Frame>,
    /// The planet the world streams, whose spin is known. Without it a planet seen from the
    /// frame of its star is reckoned as a far body, by its centre.
    pub planet: Option<&'a Planet>,
    /// The universe and its time in seconds, which say where bodies and stars are. Without
    /// them nothing resolves across frames.
    pub sky: Option<(&'a Universe, f64)>,
}

impl Resolver<'_> {
    /// Returns a resolver that knows only the frame of the anchor: enough to place markers on
    /// the planet the anchor is on.
    pub fn on(frame: Option<Frame>) -> Self {
        Self {
            frame,
            planet: None,
            sky: None,
        }
    }

    /// Returns the link from the turning frame of `body` to the anchor frame: the identity when
    /// the anchor is on `body`, the orbit and the spin of the streamed planet when the anchor is
    /// in the frame of its star, else nothing.
    pub fn link(&self, body: BodyId) -> Option<Link> {
        let frame = self.frame?;
        if frame == Frame::Surface(body) {
            return Some(Link::SAME);
        }
        let planet = self.planet.filter(|planet| planet.body == body)?;
        let (universe, time) = self.sky?;
        Link::between(frame, planet, universe, time)
    }

    /// Returns the point of `place` in the anchor frame when the two share a frame or a link:
    /// an anchor place as it is, a star place in the frame of that star, a body place on the
    /// planet the anchor is on or on the streamed planet below, turned with it. Nothing for a
    /// place that is only reached across space.
    pub fn near(&self, place: MarkerPlace) -> Option<DVec3> {
        match place {
            MarkerPlace::Anchor(at) => Some(at),
            MarkerPlace::Star(star, at) => (self.frame == Some(Frame::System(star))).then_some(at),
            MarkerPlace::Body(body, at) => Some(self.link(body)?.to_anchor(at)),
        }
    }

    /// Returns where `place` is in the universe: a body place turned with the spin of its body
    /// and moved to where the body is, a star place as an offset from its star, and an anchor
    /// place read through the anchor frame, which turns with the planet it is on.
    pub fn in_universe(&self, place: MarkerPlace) -> Option<UniPos> {
        let (universe, time) = self.sky?;
        match place {
            MarkerPlace::Body(body, at) => body_point(universe, body, at, time),
            MarkerPlace::Star(star, at) => Some(universe.star_position(star)? + at),
            MarkerPlace::Anchor(at) => ship_position(universe, self.frame?, at, time),
        }
    }

    /// Returns the point of `place` in the anchor frame, in metres: [`Resolver::near`] where it
    /// answers, so a place on the streamed planet turns with it from the ground and from orbit
    /// alike, else the place in the universe seen from the origin of the anchor frame.
    pub fn in_anchor(&self, place: MarkerPlace) -> Option<DVec3> {
        self.near(place).or_else(|| {
            let (universe, time) = self.sky?;
            let origin = ship_position(universe, self.frame?, DVec3::ZERO, time)?;
            Some(self.turned(self.in_universe(place)? - origin))
        })
    }

    /// Returns `offset`, given in the axes of the systems, in the axes of the anchor frame: on
    /// the streamed planet the sky turns against its spin, anywhere else the axes are the same.
    pub fn turned(&self, offset: DVec3) -> DVec3 {
        let time = self.sky.map_or(0.0, |(_, time)| time);
        let on = |planet: &&Planet| Some(Frame::Surface(planet.body)) == self.frame;
        let day = self.planet.filter(on);
        day.map_or(offset, |planet| {
            spin(planet.day_seconds, time).inverse() * offset
        })
    }

    /// Returns the body `place` is on and its point in the turning frame of that body, in metres
    /// from its centre: a body place as it is, an anchor place through the link of the planet
    /// the anchor is on or, from the frame of its star, of the streamed planet. Nothing for a
    /// place in the frame of a star.
    pub fn on_ground(&self, place: MarkerPlace) -> Option<(BodyId, DVec3)> {
        match place {
            MarkerPlace::Body(body, at) => Some((body, at)),
            MarkerPlace::Star(..) => None,
            MarkerPlace::Anchor(at) => {
                let body = match self.frame? {
                    Frame::Surface(body) => body,
                    _ => self.planet?.body,
                };
                Some((body, self.link(body)?.to_planet(at)))
            }
        }
    }

    /// Returns the point of `place` in the turning frame of `body`, in metres from its centre,
    /// or nothing for a place that is not on `body`.
    pub fn on_body(&self, place: MarkerPlace, body: BodyId) -> Option<DVec3> {
        let (on, at) = self.on_ground(place)?;
        (on == body).then_some(at)
    }
}

#[cfg(test)]
mod tests;
