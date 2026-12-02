//! Who sits where: the pilot and the passenger of every ship of the session, as the server
//! says, and what a player on foot or a passenger may do about them.

use std::collections::HashMap;

use abstractions_net::wire::Seat;

use super::track::Remotes;
use crate::sim::PlayerId;

impl Remotes {
    /// Returns the players in `seat` of every ship, by the owner id of the ship.
    fn row(&mut self, seat: Seat) -> &mut HashMap<PlayerId, PlayerId> {
        match seat {
            Seat::Pilot => &mut self.pilots,
            Seat::Passenger => &mut self.passengers,
        }
    }

    /// Returns the current pilot of `ship` when another or local player sits at its controls.
    pub fn pilot_of(&self, ship: PlayerId) -> Option<PlayerId> {
        self.pilots.get(&ship).copied()
    }

    /// Returns the owner id of the ship `player` sits in and the seat it holds there, if any.
    pub fn seat_of(&self, player: PlayerId) -> Option<(PlayerId, Seat)> {
        let rows = [
            (&self.pilots, Seat::Pilot),
            (&self.passengers, Seat::Passenger),
        ];
        rows.into_iter().find_map(|(row, seat)| {
            let held = row.iter().find(|(_, who)| **who == player);
            held.map(|(ship, _)| (*ship, seat))
        })
    }

    /// Returns the owner id of the ship `player` sits in, in either seat, if any.
    pub fn ship_of(&self, player: PlayerId) -> Option<PlayerId> {
        self.seat_of(player).map(|(ship, _)| ship)
    }

    /// Takes `player` out of every seat: a player sits in one seat at most.
    pub fn unseat(&mut self, player: PlayerId) {
        self.pilots.retain(|_, who| *who != player);
        self.passengers.retain(|_, who| *who != player);
    }

    /// Sits `player` in `seat` of `ship`, out of any seat it held before.
    pub fn sit(&mut self, ship: PlayerId, player: PlayerId, seat: Seat) {
        self.unseat(player);
        self.row(seat).insert(ship, player);
    }

    /// Empties `seat` of `ship` when `player` is the one who sits in it.
    pub fn stand(&mut self, ship: PlayerId, player: PlayerId, seat: Seat) {
        let row = self.row(seat);
        if row.get(&ship) == Some(&player) {
            row.remove(&ship);
        }
    }

    /// Empties both seats of `ship`, or of every ship with nothing: the ship left the session,
    /// or the session is over.
    pub fn vacate(&mut self, ship: Option<PlayerId>) {
        for row in [&mut self.pilots, &mut self.passengers] {
            row.retain(|held, _| ship.is_some_and(|ship| ship != *held));
        }
    }
}
