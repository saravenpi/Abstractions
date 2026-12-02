//! The two seats of a hull as the session draws them: a child of the hull at the eyes of the
//! body in each seat, which the robot of another player hangs from while it sits there. The
//! puppets of the other ships have them, and so has the ship of this machine, whose second
//! seat holds a friend, or whose pilot seat holds the pilot this player rides with.

use std::collections::HashMap;

use abstractions_net::wire::{Seat, ShipBody};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::net::state::Remote;
use crate::net::state::track::Track;
use crate::ship::cockpit::{Cockpit, TANDEM};
use crate::ship::{Fleet, SEAT, Ship};
use crate::sim::PlayerId;

/// The seats of a hull: the children of the hull a seated robot hangs from.
#[derive(Component, Debug, Clone, Copy)]
pub struct Seats {
    /// The pilot seat, at the eyes of the pilot.
    pub pilot: Entity,
    /// The passenger seat, at the eyes of the passenger behind.
    pub passenger: Entity,
}

impl Seats {
    /// Returns the child of the hull a robot in `seat` hangs from.
    pub fn of(&self, seat: Seat) -> Entity {
        match seat {
            Seat::Pilot => self.pilot,
            Seat::Passenger => self.passenger,
        }
    }
}

/// Gives `hull` its two seats, each a child at the eyes of the body that sits in it.
pub fn fit(commands: &mut Commands, hull: Entity) {
    let eyes = SEAT.as_vec3();
    let mut seat = |name: &'static str, at: Vec3| {
        let place = (Transform::from_translation(at), Visibility::default());
        commands.spawn((Name::new(name), place, ChildOf(hull))).id()
    };
    let seats = Seats {
        pilot: seat("Pilot seat", eyes),
        passenger: seat("Passenger seat", eyes + TANDEM),
    };
    commands.entity(hull).insert(seats);
}

/// Gives the ship of this machine its two seats, once, so the robots of the other players can
/// sit in it.
pub fn berths(mut commands: Commands, ships: Query<Entity, (With<Ship>, Without<Seats>)>) {
    for hull in &ships {
        fit(&mut commands, hull);
    }
}

/// The hulls robots sit in, and who holds the ship of this machine.
#[derive(SystemParam)]
pub struct Cabins<'w, 's> {
    /// The seats of every hull, with its cockpit.
    seats: Query<'w, 's, (&'static Seats, &'static mut Cockpit)>,
    /// What hangs from each seat.
    held: Query<'w, 's, &'static Children>,
    /// The ship of this machine.
    own: Query<'w, 's, Entity, (With<Ship>, Without<Remote>)>,
    /// Which ship the ship of this machine is, in the session.
    fleet: Option<Res<'w, Fleet>>,
}

impl Cabins<'_, '_> {
    /// Empties the seats no robot hangs from any more: its player stood up, left the session
    /// or moved to the other seat. A seat the player at this machine sits in is not one of
    /// these children, and stays.
    pub fn sweep(&mut self) {
        let Self { seats, held, .. } = self;
        let empty = |seat: Entity| !held.get(seat).is_ok_and(|kids| !kids.is_empty());
        for (anchors, mut cockpit) in seats.iter_mut() {
            if cockpit.pilot == Some(anchors.pilot) && empty(anchors.pilot) {
                cockpit.pilot = None;
            }
            if cockpit.passenger == Some(anchors.passenger) && empty(anchors.passenger) {
                cockpit.passenger = None;
            }
        }
    }

    /// Returns the hull that stands for the ship of `owner` here: the ship of this machine
    /// while this player flies or rides that ship, else its puppet among `ships`, once drawn.
    pub fn hull(
        &self,
        ships: &HashMap<PlayerId, Track<ShipBody>>,
        owner: PlayerId,
    ) -> Option<Entity> {
        let fleet = self.fleet.as_deref();
        let ours = fleet.is_some_and(|f| f.active == Some(owner) || f.riding == Some(owner));
        match ours {
            true => self.own.single().ok(),
            false => ships.get(&owner).and_then(|ship| ship.puppet),
        }
    }

    /// Sits a robot in `seat` of `hull` and returns the child of the hull it hangs from, or
    /// nothing when `hull` has no seats yet.
    pub fn sit(&mut self, hull: Entity, seat: Seat) -> Option<Entity> {
        let (anchors, mut cockpit) = self.seats.get_mut(hull).ok()?;
        let anchor = anchors.of(seat);
        let now = match seat {
            Seat::Pilot => cockpit.pilot,
            Seat::Passenger => cockpit.passenger,
        };
        if now.is_none() {
            match seat {
                Seat::Pilot => cockpit.pilot = Some(anchor),
                Seat::Passenger => cockpit.passenger = Some(anchor),
            }
        }
        Some(anchor)
    }
}
