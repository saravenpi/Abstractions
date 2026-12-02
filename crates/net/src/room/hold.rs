//! The seats of one shared ship: who sits where, which seat a player may take, and how a seat
//! is taken and left.

use super::ship::ShipHold;
use crate::log::PlayerId;
use crate::wire::{Seat, ShipPilot};

impl ShipHold {
    /// Returns the seat `player` sits in, if any.
    pub(super) fn seat_of(&self, player: PlayerId) -> Option<Seat> {
        let seats = [(self.pilot, Seat::Pilot), (self.passenger, Seat::Passenger)];
        let held = seats.into_iter().find(|(who, _)| *who == Some(player));
        held.map(|(_, seat)| seat)
    }

    /// Returns every taken seat of the ship with the player in it.
    pub(super) fn seated(&self) -> impl Iterator<Item = ShipPilot> + use<> {
        let ship = self.id;
        let seats = [(self.pilot, Seat::Pilot), (self.passenger, Seat::Passenger)];
        let taken = move |(who, seat): (Option<PlayerId>, Seat)| {
            who.map(|pilot| ShipPilot { ship, pilot, seat })
        };
        seats.into_iter().filter_map(taken)
    }

    /// Returns the seat `player` gets by asking to board: the pilot seat when it is free or
    /// already theirs, else the passenger seat when it is free or already theirs, else nothing.
    pub(super) fn offer(&self, player: PlayerId) -> Option<Seat> {
        let open = |seat: Option<PlayerId>| seat.is_none_or(|who| who == player);
        match (open(self.pilot), open(self.passenger)) {
            (true, _) => Some(Seat::Pilot),
            (false, true) => Some(Seat::Passenger),
            (false, false) => None,
        }
    }

    /// Sits `player` in `seat`. The pilot seat comes with the authority, and a passenger who
    /// takes it leaves the passenger seat.
    pub(super) fn sit(&mut self, seat: Seat, player: PlayerId) {
        match seat {
            Seat::Pilot => {
                self.passenger = self.passenger.filter(|who| *who != player);
                self.pilot = Some(player);
                self.authority = Some(player);
            }
            Seat::Passenger => self.passenger = Some(player),
        }
    }

    /// Empties the seat `player` sits in and returns it. The authority stays where it is.
    pub(super) fn vacate(&mut self, player: PlayerId) -> Option<Seat> {
        let seat = self.seat_of(player)?;
        match seat {
            Seat::Pilot => self.pilot = None,
            Seat::Passenger => self.passenger = None,
        }
        Some(seat)
    }

    /// Returns true when nobody sits in the ship.
    pub(super) fn empty(&self) -> bool {
        self.pilot.is_none() && self.passenger.is_none()
    }
}
