//! Tests of the course a crew shares: only a player seated in the ship sets it, everyone hears
//! it, and a player who boards later is told it.

use super::kit::{batch, hello, join, messages, room, star};
use crate::host::{ConnId, Host, Outbox};
use crate::ids::BodyId;
use crate::log::PlayerId;
use crate::wire::{ClientMsg, Course, Kind, ServerMsg, ShipAct, ShipEvent};

/// Sends `act` for the player on `conn`, with a clean outbox.
fn act(room: &mut super::Room, conn: ConnId, act: ShipAct, out: &mut Outbox) {
    out.clear();
    room.message(conn, ClientMsg::Ship(act), 101.0, out);
}

/// Returns the message that tells the course `course` of the ship of player 1, set by `by`.
fn told(by: u32, course: Option<Course>) -> ServerMsg {
    ServerMsg::Ship(ShipEvent::Course {
        ship: PlayerId(1),
        by: PlayerId(by),
        course,
    })
}

/// A player on foot cannot set the course of a ship. The pilot sets it and everyone hears it,
/// the friend who boards next is told it with the seat, and the passenger may change it.
#[test]
fn the_pilot_sets_the_course_and_the_passenger_is_told_it() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let c1 = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let c2 = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    let record = batch(1, Kind::Ship, star(0), 100.5, 41);
    room.datagram(c1, &record, 100.5, &mut out);
    let course = Some(Course::Body(BodyId::default()));
    let set = ShipAct::Course(PlayerId(1), course);
    act(&mut room, c2, set, &mut out);
    assert!(messages(&out, c1).is_empty());
    act(&mut room, c1, ShipAct::Board(PlayerId(1)), &mut out);
    act(&mut room, c1, set, &mut out);
    assert!(messages(&out, c1).contains(&told(1, course)));
    assert!(messages(&out, c2).contains(&told(1, course)));
    act(&mut room, c2, ShipAct::Board(PlayerId(1)), &mut out);
    assert!(messages(&out, c2).contains(&told(1, course)));
    assert!(!messages(&out, c1).contains(&told(1, course)));
    act(&mut room, c2, ShipAct::Course(PlayerId(1), None), &mut out);
    assert!(messages(&out, c1).contains(&told(2, None)));
}
