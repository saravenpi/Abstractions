//! The course a crew shares: a player seated in a ship sets it for both seats, and a player who
//! boards a ship with a course is told it.

use super::Room;
use crate::host::{ConnId, Outbox};
use crate::log::PlayerId;
use crate::wire::{Course, ServerMsg, ShipEvent};

impl Room {
    /// Sets the course of `ship` to `course` for `player` and tells everyone, when `player` sits
    /// in that ship. A player not seated in it is not heard.
    pub(super) fn set_course(
        &mut self,
        player: PlayerId,
        ship: PlayerId,
        course: Option<Course>,
        out: &mut Outbox,
    ) {
        let idx = self.fleet.slot_of(ship);
        let hold = idx.and_then(|idx| self.fleet.holds[idx].as_mut());
        let Some(hold) = hold.filter(|hold| hold.seat_of(player).is_some()) else {
            return;
        };
        hold.course = course.map(|course| (player, course));
        let by = player;
        self.broadcast(
            &ServerMsg::Ship(ShipEvent::Course { ship, by, course }),
            out,
        );
    }

    /// Tells `conn`, who just took a seat of the ship in hold slot `idx`, the course its crew
    /// set, when it has one.
    pub(super) fn tell_course(&self, conn: ConnId, idx: usize, out: &mut Outbox) {
        let Some(hold) = self.fleet.holds[idx].as_ref() else {
            return;
        };
        if let Some((by, course)) = hold.course {
            let ship = hold.id;
            let course = Some(course);
            out.send(
                conn,
                ServerMsg::Ship(ShipEvent::Course { ship, by, course }),
            );
        }
    }
}
