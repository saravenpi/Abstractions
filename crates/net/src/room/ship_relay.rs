//! Shared ship state sync on join and zero-allocation ship relay ticks.

use super::Room;
use super::relay::{due, offer, offer_record, owed};
use super::seat::{Latest, Sent};
use super::ship::ShipHold;
use crate::host::{ConnId, Outbox};
use crate::ids::StarId;
use crate::log::PlayerId;
use crate::wire::{Record, ServerMsg, ShipEvent, ShipPilot};

/// Seconds between heartbeat records resent for an unattended parked ship.
const PARKED_EVERY: f64 = 2.0;

impl Room {
    /// Sends every taken seat of every ship to `conn` upon joining, when any seat is taken, then
    /// the hold of every ship that claimed one.
    pub(super) fn tell_ships(&self, conn: ConnId, out: &mut Outbox) {
        let holds = self.fleet.holds.iter().flatten();
        let seats: Vec<ShipPilot> = holds.clone().flat_map(|hold| hold.seated()).collect();
        if !seats.is_empty() {
            out.send(conn, ServerMsg::Ship(ShipEvent::World(seats)));
        }
        for hold in holds {
            if let Some(id) = hold.cargo {
                out.send(conn, ServerMsg::Ship(ShipEvent::Hold { ship: hold.id, id }));
            }
        }
    }

    /// Marks `id`'s ship back under active ownership if another player held it while away.
    pub(super) fn rejoin_ship(&mut self, id: PlayerId) {
        if let Some(idx) = self.fleet.slot_of(id)
            && let Some(hold) = self.fleet.holds[idx].as_mut()
        {
            hold.owner_gone = false;
        }
    }

    /// Takes `player` out of the seat they hold in any ship but `target`, and clears `authority`
    /// on the other ships they held without sitting in them.
    pub(super) fn release_held(&mut self, player: PlayerId, target: PlayerId, out: &mut Outbox) {
        for idx in 0..self.fleet.holds.len() {
            let other = |hold: &&mut ShipHold| hold.id != target;
            let Some(hold) = self.fleet.holds[idx].as_mut().filter(other) else {
                continue;
            };
            if hold.seat_of(player).is_some() {
                self.unseat(idx, player, out);
            } else if hold.authority == Some(player) {
                hold.authority = None;
            }
        }
    }

    /// Removes the hold at slot `idx`.
    pub(super) fn clear_ship_slot(&mut self, idx: usize) {
        self.fleet.holds[idx] = None;
    }

    /// Relays active and parked ship records to recipient `to` into `self.batch` without allocating.
    pub(super) fn relay_ships(
        &mut self,
        to: usize,
        (conn, me, star): (ConnId, PlayerId, Option<StarId>),
        now: f64,
        out: &mut Outbox,
    ) {
        let clock = self.clock(now);
        for (idx, hold) in self.fleet.holds.iter().enumerate() {
            let Some(hold) = hold.as_ref().filter(|h| h.authority != Some(me)) else {
                continue;
            };
            let Some(newest) = hold.recent.newest() else {
                continue;
            };
            let sent = &mut self.fleet.sent[to][idx];
            if hold.authority.is_none() {
                parked(&mut self.batch, out, newest, sent, (conn, now, clock));
                continue;
            }
            if !due(newest, sent, star, now) {
                continue;
            }
            let near = star == Some(newest.star);
            let since = sent.seq.max(self.relayed);
            for latest in owed(&hold.recent, newest, since, near) {
                offer(&mut self.batch, latest, conn, out);
            }
            *sent = Sent {
                seq: newest.seq,
                at: now,
            };
        }
    }
}

/// Sends the newest record of an unattended ship to `conn` when it changed, or when the last
/// heartbeat is at least [`PARKED_EVERY`] seconds old. The record is stamped with `clock`.
fn parked(
    batch: &mut Vec<u8>,
    out: &mut Outbox,
    newest: &Latest,
    sent: &mut Sent,
    (conn, now, clock): (ConnId, f64, f64),
) {
    if newest.seq > sent.seq || now - sent.at >= PARKED_EVERY {
        let mut head = newest.head;
        head.time = clock;
        let rec = Record {
            head,
            body: &newest.body,
        };
        offer_record(batch, rec, conn, out);
        *sent = Sent {
            seq: newest.seq,
            at: now,
        };
    }
}
