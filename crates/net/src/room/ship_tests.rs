//! Tests of shared ship ownership, the two seats, authority handoff, parked heartbeats and
//! disconnects.

use super::kit::{batch, heads, hello, join, messages, room, star};
use crate::host::{Host, Outbox};
use crate::log::PlayerId;
use crate::wire::{ClientMsg, Kind, Seat, ServerMsg, ShipAct, ShipEvent, ShipPilot};

/// Sends one `Kind::Ship` datagram on behalf of `conn` stamped for ship `ship_id`.
fn send_ship(
    room: &mut super::Room,
    conn: crate::host::ConnId,
    ship_id: u32,
    now: f64,
    out: &mut Outbox,
) {
    let bytes = batch(ship_id, Kind::Ship, star(0), now, 41);
    room.datagram(conn, &bytes, now, out);
}

/// Returns the message that tells everyone `pilot` took `seat` of the ship of `ship`.
fn boarded(ship: u32, pilot: u32, seat: Seat) -> ServerMsg {
    ServerMsg::Ship(ShipEvent::Boarded {
        ship: PlayerId(ship),
        pilot: PlayerId(pilot),
        seat,
    })
}

/// Asks the room to give the player on `conn` a seat of the ship of `ship`, with a clean outbox.
fn ask(room: &mut super::Room, conn: crate::host::ConnId, ship: u32, out: &mut Outbox) {
    out.clear();
    let board = ClientMsg::Ship(ShipAct::Board(PlayerId(ship)));
    room.message(conn, board, 101.0, out);
}

/// The first player to board an empty ship takes the pilot seat with the authority, the second
/// takes the passenger seat, and a third is refused. The records of the pilot are the ones the
/// room relays, and the owner gets them back.
#[test]
fn two_players_take_two_seats_and_a_third_is_refused() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let c1 = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let c2 = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    let c3 = join(&mut room, 3, hello("Cy", 3), 100.0, &mut out);
    let c4 = join(&mut room, 4, hello("Di", 4), 100.0, &mut out);
    send_ship(&mut room, c1, 1, 100.5, &mut out);
    send_ship(&mut room, c3, 3, 100.5, &mut out);
    ask(&mut room, c2, 1, &mut out);
    assert!(messages(&out, c1).contains(&boarded(1, 2, Seat::Pilot)));
    assert!(messages(&out, c2).contains(&boarded(1, 2, Seat::Pilot)));
    ask(&mut room, c3, 1, &mut out);
    for conn in [c1, c2, c3, c4] {
        assert!(messages(&out, conn).contains(&boarded(1, 3, Seat::Passenger)));
    }
    ask(&mut room, c4, 1, &mut out);
    assert_eq!(
        messages(&out, c4),
        vec![ServerMsg::Ship(ShipEvent::Denied(PlayerId(1)))]
    );
    out.clear();
    send_ship(&mut room, c1, 1, 101.2, &mut out);
    send_ship(&mut room, c3, 1, 101.2, &mut out);
    send_ship(&mut room, c2, 1, 101.2, &mut out);
    room.tick(101.2, &mut out);
    let ship = |head: &crate::wire::Head| head.kind == Kind::Ship && head.player == PlayerId(1);
    assert!(heads(&out, c1).iter().any(ship));
    assert!(heads(&out, c3).iter().any(ship));
    assert!(!heads(&out, c2).iter().any(ship));
}

/// A player who joins late is told both seats. When the pilot leaves, the passenger stays
/// seated, and asking again moves them to the pilot seat, which frees the passenger seat for
/// the next player.
#[test]
fn a_late_joiner_sees_both_seats_and_the_passenger_takes_the_helm() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let c1 = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let c2 = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    send_ship(&mut room, c1, 1, 100.5, &mut out);
    ask(&mut room, c1, 1, &mut out);
    ask(&mut room, c2, 1, &mut out);
    assert!(messages(&out, c1).contains(&boarded(1, 2, Seat::Passenger)));
    out.clear();
    let c3 = join(&mut room, 3, hello("Cy", 3), 102.0, &mut out);
    let seat = |pilot: u32, seat: Seat| ShipPilot {
        ship: PlayerId(1),
        pilot: PlayerId(pilot),
        seat,
    };
    let world = vec![seat(1, Seat::Pilot), seat(2, Seat::Passenger)];
    assert!(messages(&out, c3).contains(&ServerMsg::Ship(ShipEvent::World(world))));
    out.clear();
    let leave = ClientMsg::Ship(ShipAct::Leave(PlayerId(1)));
    room.message(c1, leave, 103.0, &mut out);
    let left = ServerMsg::Ship(ShipEvent::Left {
        ship: PlayerId(1),
        pilot: PlayerId(1),
        seat: Seat::Pilot,
    });
    assert_eq!(messages(&out, c2), vec![left]);
    ask(&mut room, c2, 1, &mut out);
    assert!(messages(&out, c3).contains(&boarded(1, 2, Seat::Pilot)));
    ask(&mut room, c1, 1, &mut out);
    assert!(messages(&out, c1).contains(&boarded(1, 1, Seat::Passenger)));
}

/// A ship whose owner and pilot is gone stays in the session while its passenger sits in it,
/// and leaves with them.
#[test]
fn a_ship_stays_while_its_passenger_is_aboard() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let c1 = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let c2 = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    send_ship(&mut room, c1, 1, 100.5, &mut out);
    ask(&mut room, c1, 1, &mut out);
    ask(&mut room, c2, 1, &mut out);
    out.clear();
    room.message(c1, ClientMsg::Bye, 103.0, &mut out);
    let gone = ServerMsg::Ship(ShipEvent::Gone(PlayerId(1)));
    assert!(!messages(&out, c2).contains(&gone));
    out.clear();
    let leave = ClientMsg::Ship(ShipAct::Leave(PlayerId(1)));
    room.message(c2, leave, 104.0, &mut out);
    let left = ServerMsg::Ship(ShipEvent::Left {
        ship: PlayerId(1),
        pilot: PlayerId(2),
        seat: Seat::Passenger,
    });
    assert_eq!(messages(&out, c2), vec![left, gone]);
}

/// Switching to another ship puts the player's parked ship on 2-second server heartbeats, and an
/// owner leaving keeps their ship alive while another player still pilots it.
#[test]
fn parked_heartbeats_and_disconnect_while_piloted() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let c1 = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let c2 = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    send_ship(&mut room, c1, 1, 100.2, &mut out);
    send_ship(&mut room, c2, 2, 100.2, &mut out);
    room.tick(100.2, &mut out);
    room.message(
        c2,
        ClientMsg::Ship(ShipAct::Board(PlayerId(1))),
        100.5,
        &mut out,
    );
    room.tick(100.5, &mut out);
    out.clear();
    room.tick(103.0, &mut out);
    let h1 = heads(&out, c1);
    assert!(h1.iter().any(|h| h.kind == Kind::Ship
        && h.player == PlayerId(2)
        && (h.time - 5003.0).abs() < 1e-6));
    out.clear();
    room.message(c1, ClientMsg::Bye, 103.5, &mut out);
    assert!(!messages(&out, c2).contains(&ServerMsg::Ship(ShipEvent::Gone(PlayerId(1)))));
    let c3 = join(&mut room, 3, hello("Cy", 3), 104.0, &mut out);
    let world = ServerMsg::Ship(ShipEvent::World(vec![ShipPilot {
        ship: PlayerId(1),
        pilot: PlayerId(2),
        seat: Seat::Pilot,
    }]));
    assert!(messages(&out, c3).contains(&world));
    out.clear();
    room.message(
        c2,
        ClientMsg::Ship(ShipAct::Leave(PlayerId(1))),
        104.5,
        &mut out,
    );
    assert!(messages(&out, c3).contains(&ServerMsg::Ship(ShipEvent::Gone(PlayerId(1)))));
}
