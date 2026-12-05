//! When the prompt line offers the orbital cruise or the flight home: once a flight, for
//! [`OFFER_SECONDS`] after the cruise first becomes ready, then not again until the ship lands or
//! the player leaves the seat. Home is offered only while it is worth flying to: on another
//! planet, or farther than [`HOME_FAR`] from the base.

use bevy::prelude::*;

use super::context::{Context, Where};
use super::tune::{HOME_FAR, OFFER_SECONDS};
use crate::home::Base;
use crate::ship::{Orbital, Ship};
use crate::space::{Frame, Location, Travel};

/// The offer of the cruise in the flight under way.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Offer {
    /// Seconds the offer still shows, while it shows.
    pub left: Option<f32>,
    /// Whether the offer was shown in this flight.
    pub spent: bool,
    /// Whether the offer is to fly home: there is a base, and it is worth flying to.
    pub home: bool,
}

impl Offer {
    /// Returns the offer `dt` seconds later, in a flight that goes on while `flying`, with the
    /// cruise `ready` or not. It opens the first time the cruise is ready and closes after
    /// [`OFFER_SECONDS`]. Landing or leaving the seat ends the flight, and the next flight may
    /// offer again.
    pub fn step(self, flying: bool, ready: bool, dt: f32) -> Offer {
        if !flying {
            return Offer {
                home: self.home,
                ..Offer::default()
            };
        }
        let left = match self.left {
            Some(left) => Some(left - dt).filter(|left| *left > 0.0),
            None if ready && !self.spent => Some(OFFER_SECONDS),
            None => None,
        };
        Offer {
            left,
            spent: self.spent || left.is_some(),
            ..self
        }
    }

    /// Returns whether the offer shows now.
    pub fn shown(&self) -> bool {
        self.left.is_some()
    }
}

/// Returns whether home is worth flying to from `ship`: the base stands on another planet, or
/// more than [`HOME_FAR`] metres away. Out of the frame of a planet, the ship is far from any
/// base.
pub fn far(ship: &Ship, base: &Base) -> bool {
    match ship.frame {
        Frame::Surface(body) if body == base.body => ship.pos.distance(base.centre) > HOME_FAR,
        _ => true,
    }
}

/// Follows the offer through the flight: a flight is the time the player sits in the ship off
/// the ground.
pub(super) fn watch(
    (time, now): (Res<Time>, Res<Where>),
    (location, orbital): (Option<Res<Location>>, Res<Orbital>),
    (ships, base): (Query<&Ship>, Option<Res<Base>>),
    mut offer: ResMut<Offer>,
) {
    let seated = location.is_some_and(|at| at.travel == Travel::InShip);
    let flying = seated && now.0 != Context::ShipLanded;
    let home = base
        .zip(ships.iter().next())
        .is_some_and(|(base, ship)| far(ship, &base));
    let next = Offer {
        home,
        ..offer.step(flying, orbital.ready(), time.delta_secs())
    };
    offer.set_if_neq(next);
}
