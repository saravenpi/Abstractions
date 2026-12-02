//! Tests of who steers an animal when two clients see it: they settle on one authority and the other
//! follows it to the same place, a late joiner gets the animals that are already there, and an animal
//! its authority lets go is taken over at once, from where it stands.

use std::time::Duration;

use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{
    FAUNA_RELEASE, FaunaPose, Frame, Head, Kind, Record, decode_fauna, encode_fauna, push, records,
};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::FaunaNet;
use super::tests::{YOU, fauna_app, ground, linked, peer_robot, spawn_beasts};
use crate::fauna::{Beast, Fade, RemoteFauna};
use crate::net::link::{Link, Script};
use crate::world::dither::Way;

/// The player of the second client of these tests: a higher number than [`YOU`], so [`YOU`] wins a tie.
const PEER: PlayerId = PlayerId(7);

/// The animal both clients draw.
const KEY: (u64, u8) = (900, 0);

/// Returns an app welcomed as `player` on the home planet, stepping 0.11 s a frame, that knows of a
/// robot of `other` standing on the same ground, and its scripted wire.
pub(super) fn client(tag: &str, (player, other): (PlayerId, PlayerId)) -> (App, Script) {
    let mut app = fauna_app(tag);
    let step = Duration::from_secs_f64(0.11);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
    let script = linked(&mut app);
    app.world_mut().resource_mut::<Link>().you = Some(player);
    let (body, spot) = ground();
    let robot = peer_robot(other, Frame::Surface(body), spot);
    let mut wire = script.lock().unwrap();
    wire.events.push_back(ClientEvent::Datagram(robot));
    drop(wire);
    (app, script)
}

/// Hands every datagram `from` sent to `to`, as the room relays them.
fn relay(from: &Script, to: &Script) {
    let sent = std::mem::take(&mut from.lock().unwrap().datagrams);
    let mut wire = to.lock().unwrap();
    for datagram in sent {
        wire.events.push_back(ClientEvent::Datagram(datagram));
    }
}

/// Steps both clients `rounds` times, relaying what each sent to the other in between.
fn exchange(a: (&mut App, &Script), b: (&mut App, &Script), rounds: usize) {
    for _ in 0..rounds {
        a.0.update();
        b.0.update();
        relay(a.1, b.1);
        relay(b.1, a.1);
    }
}

/// Returns the planet position of the animal [`KEY`] as `app` draws it.
fn place(app: &mut App) -> DVec3 {
    let world = app.world_mut();
    let mut beasts = world.query::<&Beast>();
    let beast = beasts.iter(world).find(|b| b.lead.key() == KEY);
    beast.map_or(DVec3::ZERO, |b| b.spot.planet(b.motion.root.place))
}

/// Returns one fauna datagram from `sender` holding the animal `key` at `pos` with the stance `stance`.
pub(super) fn pose(
    sender: PlayerId,
    key: (u64, u8),
    pos: DVec3,
    (stance, time): (u8, f64),
) -> Vec<u8> {
    let pose = FaunaPose {
        herd: key.0,
        slot: key.1,
        species: 2,
        pos,
        vel: Vec3::ZERO,
        heading: Vec3::X,
        stance,
        excite: 0.0,
    };
    let mut body = Vec::new();
    encode_fauna(pos, &[pose], &mut body);
    let head = Head {
        player: sender,
        kind: Kind::Fauna,
        frame: Frame::Surface(ground().0),
        time,
        flags: 0,
    };
    let mut datagram = Vec::new();
    push(&mut datagram, &Record { head, body: &body });
    datagram
}

/// Two clients that both draw one animal settle on one authority after one exchange, the lower player,
/// and never both steer it afterwards; the other follows a target at the place the authority draws it,
/// within half a metre. A third client that joins late and draws nothing gets the same animal at the same place.
#[test]
fn two_clients_agree_on_one_authority_and_one_place() {
    let (mut a, wire_a) = client("pair-a", (YOU, PEER));
    let (mut b, wire_b) = client("pair-b", (PEER, YOU));
    let (body, spot) = ground();
    spawn_beasts(&mut a, body, spot, 1);
    spawn_beasts(&mut b, body, spot + DVec3::X * 3.0, 1);
    exchange((&mut a, &wire_a), (&mut b, &wire_b), 3);
    for round in 0..5 {
        exchange((&mut a, &wire_a), (&mut b, &wire_b), 1);
        let (mine, theirs) = (
            a.world().resource::<FaunaNet>().owned.contains(&KEY),
            b.world().resource::<FaunaNet>().owned.contains(&KEY),
        );
        assert!(
            mine && !theirs,
            "round {round}: authority {mine} and {theirs}"
        );
    }
    let shown = place(&mut a);
    let target = b.world().resource::<RemoteFauna>().get(KEY).copied();
    let apart = target.map_or(f64::MAX, |t| t.pos.distance(shown));
    assert!(apart < 0.5, "the follower is {apart} m from the animal");
    let (mut late, wire_late) = client("pair-late", (PlayerId(9), YOU));
    a.update();
    relay(&wire_a, &wire_late);
    late.update();
    let joined = late.world().resource::<RemoteFauna>().get(KEY).copied();
    let joined = joined.expect("the late joiner did not get the animal");
    assert!(joined.pos.distance(shown) < 0.5 && joined.species == 0);
}

/// An animal that fades out on its authority goes out as a release, and the follower that still draws
/// it steers it from its next batch on, from where it stood: no lease to wait out. The first authority
/// then follows the new one.
#[test]
fn a_released_animal_is_taken_over_at_once() {
    let (mut a, wire_a) = client("hand-a", (YOU, PEER));
    let (mut b, wire_b) = client("hand-b", (PEER, YOU));
    let (body, spot) = ground();
    spawn_beasts(&mut a, body, spot, 1);
    spawn_beasts(&mut b, body, spot, 1);
    exchange((&mut a, &wire_a), (&mut b, &wire_b), 4);
    assert!(b.world().resource::<RemoteFauna>().contains(KEY));
    let before = place(&mut b);
    let world = a.world_mut();
    let mut beasts = world.query::<&mut Beast>();
    for mut beast in beasts.iter_mut(world) {
        beast.fade = Fade::new(Way::Leave, 0.0);
    }
    a.update();
    let sent = wire_a.lock().unwrap().datagrams.clone();
    let fauna = |r: &Record| r.head.kind == Kind::Fauna;
    let poses = sent
        .iter()
        .flat_map(|d| records(d).filter(fauna).collect::<Vec<_>>())
        .flat_map(|r| decode_fauna(r.body).unwrap().poses);
    assert!(poses.into_iter().any(|p| p.stance == FAUNA_RELEASE));
    assert!(!a.world().resource::<FaunaNet>().owned.contains(&KEY));
    relay(&wire_a, &wire_b);
    exchange((&mut a, &wire_a), (&mut b, &wire_b), 2);
    assert!(b.world().resource::<FaunaNet>().owned.contains(&KEY));
    assert!(!b.world().resource::<RemoteFauna>().contains(KEY));
    let jump = place(&mut b).distance(before);
    assert!(jump < 0.5, "the animal jumped {jump} m at the hand-over");
    let owners = &a.world().resource::<FaunaNet>().owners;
    assert_eq!(owners.get(&KEY).map(|slot| slot.owner), Some(PEER));
}

/// A release frees an animal only when its owner sends it: one from another player changes nothing.
#[test]
fn only_the_owner_releases_an_animal() {
    let (mut app, script) = client("release", (YOU, PEER));
    let spot = ground().1;
    let send = |sender: u32, stance: u8, time: f64| {
        let datagram = pose(PlayerId(sender), (20, 0), spot, (stance, time));
        let mut wire = script.lock().unwrap();
        wire.events.push_back(ClientEvent::Datagram(datagram));
    };
    send(5, 0, 1.0);
    app.update();
    assert!(app.world().resource::<RemoteFauna>().contains((20, 0)));
    send(6, FAUNA_RELEASE, 1.1);
    app.update();
    assert!(app.world().resource::<RemoteFauna>().contains((20, 0)));
    send(5, FAUNA_RELEASE, 1.2);
    app.update();
    assert!(!app.world().resource::<RemoteFauna>().contains((20, 0)));
}
