//! The two seats of a shared ship: who takes which, who leaves, and what the room tells the
//! others. The pilot seat comes with the authority over the state of the ship; the passenger
//! seat comes with nothing.

use super::Room;
use crate::host::{ConnId, Outbox};
use crate::log::PlayerId;
use crate::wire::{ServerMsg, ShipEvent};

impl Room {
    /// Gives `player` a seat of `ship_id` and tells everyone: the pilot seat with the authority
    /// when it is free, else the passenger seat; the player is then told the course of the ship.
    /// With both seats taken by others, or no such ship, the player alone is told it was refused.
    pub(super) fn board_ship(
        &mut self,
        conn: ConnId,
        player: PlayerId,
        ship_id: PlayerId,
        out: &mut Outbox,
    ) {
        let idx = match self.fleet.slot_of(ship_id) {
            None if ship_id == player => self.fleet.ensure(ship_id),
            found => found,
        };
        let hold = idx.and_then(|idx| self.fleet.holds[idx].as_ref());
        let Some((idx, seat)) = idx.zip(hold.and_then(|hold| hold.offer(player))) else {
            return out.send(conn, ServerMsg::Ship(ShipEvent::Denied(ship_id)));
        };
        self.release_held(player, ship_id, out);
        if let Some(hold) = self.fleet.holds[idx].as_mut() {
            hold.sit(seat, player);
        }
        let boarded = ShipEvent::Boarded {
            ship: ship_id,
            pilot: player,
            seat,
        };
        self.broadcast(&ServerMsg::Ship(boarded), out);
        self.tell_course(conn, idx, out);
    }

    /// Takes `player` out of the seat they hold in `ship_id`, if any.
    pub(super) fn leave_ship(&mut self, player: PlayerId, ship_id: PlayerId, out: &mut Outbox) {
        if let Some(idx) = self.fleet.slot_of(ship_id) {
            self.unseat(idx, player, out);
        }
    }

    /// Takes `player` out of the seat they hold in the ship of slot `idx` and tells everyone. A
    /// ship whose owner is gone leaves the session with the last player who sat in it.
    pub(super) fn unseat(&mut self, idx: usize, player: PlayerId, out: &mut Outbox) {
        let Some(hold) = self.fleet.holds[idx].as_mut() else {
            return;
        };
        let Some(seat) = hold.vacate(player) else {
            return;
        };
        let (ship, gone) = (hold.id, hold.owner_gone && hold.empty());
        let left = ShipEvent::Left {
            ship,
            pilot: player,
            seat,
        };
        self.broadcast(&ServerMsg::Ship(left), out);
        if gone {
            self.clear_ship_slot(idx);
            self.broadcast(&ServerMsg::Ship(ShipEvent::Gone(ship)), out);
        }
    }

    /// Cleans up ship seats and authorities when `leaving` disconnects. Their own ship stays in
    /// the session while another player sits in it, pilot or passenger.
    pub(super) fn leave_ships(&mut self, leaving: PlayerId, out: &mut Outbox) {
        for idx in 0..self.fleet.holds.len() {
            let Some(hold) = self.fleet.holds[idx].as_mut() else {
                continue;
            };
            hold.authority = hold.authority.filter(|who| *who != leaving);
            let own = hold.id == leaving;
            hold.owner_gone |= own;
            let (ship, lone) = (hold.id, own && hold.empty());
            self.unseat(idx, leaving, out);
            if lone {
                self.clear_ship_slot(idx);
                self.broadcast(&ServerMsg::Ship(ShipEvent::Gone(ship)), out);
            }
        }
    }
}
