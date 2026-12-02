//! Client-side tests of the passenger seat: this player is given the second seat of a friend's
//! ship, the ship of this machine becomes its copy, and the copy follows the ship through a
//! frame change, placed from the ship and not from where the player stood.

use abstractions_net::io::ClientEvent;
use abstractions_net::wire::{self, Body, Head, Kind, Record, Seat, ServerMsg, ShipBody};
use abstractions_net::wire::{ShipEvent, ShipPilot, push};
use bevy::math::DVec3;
use bevy::prelude::*;

use super::fleet::{ship_app, ship_batch};
use super::stage::{SEED, YOU, frame_at};
use crate::net::link::Script;
use crate::net::state::track::Remotes;
use crate::ship::{BoardGrant, Fleet, Helm, Pace, Ship};
use crate::sim::PlayerId;
use crate::space::Frame;
use crate::universe::Universe;

/// The friend whose ship is ridden.
const FRIEND: PlayerId = PlayerId(7);

/// Returns a batch holding the ship of [`FRIEND`] in flight at `pos` in `frame` at `time`, the
/// lever half open and the stick pulled.
fn flown(frame: wire::Frame, pos: DVec3, time: f64) -> Vec<u8> {
    let body = ShipBody {
        position: pos,
        throttle: 0.5,
        stick: [1.0, 0.0],
        ..ShipBody::default()
    };
    let mut bytes = Vec::new();
    body.encode(&frame, &mut bytes);
    let head = Head {
        player: FRIEND,
        kind: Kind::Ship,
        frame,
        time,
        flags: 0,
    };
    let mut out = Vec::new();
    push(&mut out, &Record { head, body: &bytes });
    out
}

/// Tells the client that `who` took `seat` of the ship of [`FRIEND`].
fn seated(script: &Script, who: PlayerId, seat: Seat) {
    let event = ShipEvent::Boarded {
        ship: FRIEND,
        pilot: who,
        seat,
    };
    let mut wire = script.lock().unwrap();
    let told = ClientEvent::Message(ServerMsg::Ship(event));
    wire.events.push_back(told);
}

/// Runs 45 frames from the time `from`, a thirtieth of a second each, a record of the ship of
/// [`FRIEND`] in flight at `pos` in `frame` arriving on each, and returns the time of the last:
/// long enough for the jitter buffer to hold nothing but these records.
fn fly(app: &mut App, script: &Script, (frame, pos): (wire::Frame, DVec3), from: f64) -> f64 {
    let mut time = from;
    for step in 0..45 {
        time = from + f64::from(step) / 30.0;
        let batch = ClientEvent::Datagram(flown(frame, pos, time));
        script.lock().unwrap().events.push_back(batch);
        frame_at(app, time);
    }
    time
}

/// Returns the ship of this machine.
fn copy(app: &mut App) -> Ship {
    let mut ships = app.world_mut().query::<&Ship>();
    ships.single(app.world()).expect("a ship").clone()
}

/// Returns an app where the ship of [`FRIEND`] is parked near this player, the friend sits in
/// its pilot seat and this player was given its passenger seat, with the script of the link and
/// the home planet and the spot of its ground the player stands on.
fn aboard(tag: &str) -> (App, Script, wire::Frame, DVec3) {
    let (mut app, script, home, spot) = ship_app(tag);
    app.init_resource::<Helm>().init_resource::<Pace>();
    let parked = (spot + DVec3::X * 25.0).normalize() * (spot.length() + 2.0);
    for step in 0..5 {
        let time = 500.0 + f64::from(step) / 30.0;
        let batch = ship_batch(FRIEND, wire::Frame::Surface(home), parked, time);
        let batch = ClientEvent::Datagram(batch);
        script.lock().unwrap().events.push_back(batch);
        frame_at(&mut app, time);
    }
    seated(&script, FRIEND, Seat::Pilot);
    seated(&script, YOU, Seat::Passenger);
    frame_at(&mut app, 500.2);
    (app, script, wire::Frame::Around(home), spot)
}

/// Given the passenger seat of a friend's ship, this player rides it: no ship is active here,
/// the ship flown before is kept as a track, and the track of the friend's ship stays to move
/// the copy.
#[test]
fn the_second_seat_makes_this_player_a_passenger() {
    let (app, ..) = aboard("ride-seat");
    let fleet = app.world().resource::<Fleet>().clone();
    assert_eq!((fleet.active, fleet.riding), (None, Some(FRIEND)));
    assert!(matches!(fleet.granted, Some(BoardGrant::Remote(_))));
    let remotes = app.world().resource::<Remotes>();
    assert!(remotes.ships.contains_key(&YOU) && remotes.ships.contains_key(&FRIEND));
    assert_eq!(remotes.seat_of(YOU), Some((FRIEND, Seat::Passenger)));
    assert_eq!(remotes.seat_of(FRIEND), Some((FRIEND, Seat::Pilot)));
}

/// In flight the copy is where the records put the ship, not where the player stood, with the
/// lever and the stick of the pilot. When the copy changes frame, as the flight does on
/// leaving a planet, it is still at the ship.
#[test]
fn a_passenger_follows_the_ship_across_a_frame_change() {
    let (mut app, script, around, spot) = aboard("ride-follow");
    let wire::Frame::Around(home) = around else {
        return;
    };
    let high = spot.normalize() * (spot.length() + 5000.0);
    let around = (around, high);
    fly(&mut app, &script, around, 501.0);
    let ship = copy(&mut app);
    assert_eq!(ship.frame, Frame::Surface(home));
    assert!((ship.pos.length() - high.length()).abs() < 5.0, "{ship:?}");
    assert!(!ship.landed && (ship.throttle - 0.5).abs() < 0.02);
    assert!(app.world().resource::<Helm>().controls.turn.x > 0.9);
    let mut ships = app.world_mut().query::<&mut Ship>();
    let mut held = ships.single_mut(app.world_mut()).expect("a ship");
    held.frame = Frame::System(home.star);
    let now = fly(&mut app, &script, around, 503.0);
    let ship = copy(&mut app);
    let planet = Universe::new(SEED).planet(home).position(now);
    assert_eq!(ship.frame, Frame::System(home.star));
    assert!(ship.pos.distance(planet + high) < 5.0, "{ship:?}");
}

/// A late joiner is told both seats of a ship and keeps both, and a friend in the passenger
/// seat of the ship this player flies does not take the ship away.
#[test]
fn both_seats_are_kept_and_a_passenger_takes_no_ship() {
    let (mut app, script, _, _) = ship_app("ride-seats");
    frame_at(&mut app, 500.0);
    let third = PlayerId(8);
    let taken = |pilot: PlayerId, seat: Seat| ShipPilot {
        ship: FRIEND,
        pilot,
        seat,
    };
    let world = vec![taken(FRIEND, Seat::Pilot), taken(third, Seat::Passenger)];
    let told = ClientEvent::Message(ServerMsg::Ship(ShipEvent::World(world)));
    script.lock().unwrap().events.push_back(told);
    frame_at(&mut app, 500.1);
    let remotes = app.world().resource::<Remotes>();
    assert_eq!(remotes.seat_of(FRIEND), Some((FRIEND, Seat::Pilot)));
    assert_eq!(remotes.seat_of(third), Some((FRIEND, Seat::Passenger)));
    let guest = ShipEvent::Boarded {
        ship: YOU,
        pilot: third,
        seat: Seat::Passenger,
    };
    let told = ClientEvent::Message(ServerMsg::Ship(guest));
    script.lock().unwrap().events.push_back(told);
    frame_at(&mut app, 500.2);
    let fleet = app.world().resource::<Fleet>();
    assert_eq!(fleet.active, Some(YOU));
    assert!(!fleet.yield_local && fleet.riding.is_none());
    let remotes = app.world().resource::<Remotes>();
    assert_eq!(remotes.seat_of(third), Some((YOU, Seat::Passenger)));
    assert!(!remotes.passengers.contains_key(&FRIEND));
}
