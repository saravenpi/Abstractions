//! The two seats in a session: the seat a player on foot is offered, the grant of the server
//! that seats the player, and the pilot seat a passenger may take once it is empty.

use avian3d::prelude::ColliderDisabled;
use bevy::prelude::*;

use super::fleet::BoardGrant;
use super::{Dock, Fleet};
use crate::player::{Verb, seat};
use crate::ship::ShipEvent;
use crate::ship::body::Ship;
use crate::sim::PlayerId;
use crate::space::{Placed, Travel};

/// The ship a player on foot would board and how the prompt names the seat.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Berth {
    /// True in a session, where the server gives the seat.
    pub(super) online: bool,
    /// Owner id of the ship to ask a seat of, in a session.
    pub(super) target: Option<PlayerId>,
    /// The seat the prompt names: nothing out of a session, where the only seat taken is the
    /// pilot seat, else "pilot" or "passenger".
    pub(super) seat: &'static str,
    /// True in a session while the only ship in reach has both seats taken.
    pub(super) full: bool,
}

impl Fleet {
    /// Returns the ship a player on foot would board: the local ship when `near_local`, else
    /// the remote ship in reach, whose pilot seat may be taken already.
    pub(super) fn berth(&self, near_local: bool) -> Berth {
        let target = if near_local {
            self.active
        } else {
            self.near_remote
        };
        let seat = match (self.online, !near_local && self.near_crewed) {
            (false, _) => "",
            (true, false) => "pilot",
            (true, true) => "passenger",
        };
        Berth {
            online: self.online,
            target,
            seat,
            full: self.online && self.near_full,
        }
    }

    /// Books that the player stepped out of the ship: the seat to give back to the server, and
    /// the copy of a ship ridden as a passenger to hide, since its pilot keeps the real one.
    pub(super) fn stepped_out(&mut self) {
        let rode = self.riding.take();
        self.yield_local |= rode.is_some();
        self.helm_free = false;
        self.pending_leave = rode.or(self.active);
    }
}

/// Applies an approved online boarding grant, swapping remote ship state in when needed, and seats
/// the player inside the local `Ship` entity.
pub(super) fn apply_grant(
    grant: BoardGrant,
    dock: &mut Dock,
    commands: &mut Commands,
    (entity, ship, placed, vis): (Entity, &mut Ship, &mut Placed, &mut Visibility),
) {
    if let BoardGrant::Remote(s) = grant {
        let mut next = Ship::at_rest(s.frame, s.pos, s.rot);
        next.vel = s.vel;
        next.landed = s.landed;
        next.touching = s.landed;
        next.damage = s.damage;
        next.gear = s.gear;
        next.stowed = s.gear < 0.5;
        next.headlight = s.headlight;
        *ship = next;
        *placed = Placed {
            pos: s.pos,
            rot: s.rot,
        };
        dock.autopilot.cancel();
    }
    *vis = Visibility::Inherited;
    commands.entity(entity).remove::<ColliderDisabled>();
    dock.location.travel = Travel::InShip;
    commands.queue(|world: &mut World| seat(world, true));
    dock.events.write(ShipEvent::Boarded);
}

/// Offers the empty pilot seat to the passenger of a ship, on the warp key, which a passenger
/// has no other use for, and asks the server for it on a press. The key is its own, so it acts
/// whatever the right mouse button is offered.
pub(super) fn take_helm(dock: &mut Dock) {
    let key = dock.settings.controls.keys.ship.warp;
    let pressed = dock.keys.just_pressed(key);
    let Some(fleet) = dock.fleet.as_deref_mut().filter(|fleet| fleet.helm_free) else {
        return;
    };
    let Some(ship) = fleet.riding else {
        return;
    };
    dock.interact.offer(Verb::Helm, "");
    if pressed {
        fleet.pending_board = Some(ship);
    }
}
