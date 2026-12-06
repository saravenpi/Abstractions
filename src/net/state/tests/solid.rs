//! The robot of another player is solid here: its puppet carries the kinematic body of
//! `player::puppet_body`, which lets everything through while the robot sits and is solid again
//! once it stands.

use abstractions_net::io::ClientEvent;
use abstractions_net::wire::{Body, Frame, Head, Kind, Record, RobotBody, push};
use avian3d::prelude::*;
use bevy::prelude::*;

use super::stage::{app, frame_at, ground, linked};
use crate::avatar::Mode;
use crate::net::Remote;
use crate::net::link::Script;
use crate::sim::PlayerId;
use crate::world::ANIMALS;

/// The friend whose robot is drawn.
const FRIEND: PlayerId = PlayerId(7);

/// Universe time the records start at.
const START: f64 = 500.0;

/// Returns a batch holding the robot of [`FRIEND`] standing still on the ground spot of `frame`
/// at universe time `time`, in `mode`.
fn still(frame: Frame, time: f64, mode: Mode) -> Vec<u8> {
    let (_, spot) = ground();
    let rank = Mode::ALL.iter().position(|m| *m == mode).expect("a mode");
    let body = RobotBody {
        position: spot,
        mode: rank as u8,
        ..RobotBody::default()
    };
    let mut bytes = Vec::new();
    body.encode(&frame, &mut bytes);
    let head = Head {
        player: FRIEND,
        kind: Kind::Robot,
        frame,
        time,
        flags: 0,
    };
    let mut batch = Vec::new();
    push(&mut batch, &Record { head, body: &bytes });
    batch
}

/// Runs 45 frames of a thirtieth of a second from `from`, a record of [`FRIEND`] in `mode`
/// arriving on each, and returns the time after the last.
fn hold(app: &mut App, script: &Script, mode: Mode, from: f64) -> f64 {
    let (home, _) = ground();
    let mut time = from;
    for _ in 0..45 {
        let batch = still(Frame::Surface(home), time, mode);
        script
            .lock()
            .unwrap()
            .events
            .push_back(ClientEvent::Datagram(batch));
        frame_at(app, time);
        time += 1.0 / 30.0;
    }
    time
}

/// Returns the body of the one robot puppet: its rigid body, its layers, and whether its
/// collider lets everything through.
fn body(app: &mut App) -> (RigidBody, CollisionLayers, bool) {
    let mut query = app.world_mut().query_filtered::<(
        &RigidBody,
        &CollisionLayers,
        Has<Collider>,
        Has<ColliderDisabled>,
    ), With<Remote>>();
    let (rigid, layers, shaped, loose) = query.single(app.world()).expect("one robot puppet");
    assert!(shaped, "the robot puppet has no collider");
    (*rigid, *layers, loose)
}

/// A friend's robot standing here is a kinematic body on the layer of the bodies; seated, it
/// lets everything through; standing up again, it is solid again.
#[test]
fn a_remote_robot_is_solid_while_it_stands() {
    let mut app = app("solid");
    let script = linked(&mut app);
    let time = hold(&mut app, &script, Mode::Idle, START);
    let (rigid, layers, loose) = body(&mut app);
    assert_eq!(rigid, RigidBody::Kinematic);
    assert_eq!(layers.memberships, ANIMALS);
    assert!(!loose, "a standing robot lets everything through");
    let time = hold(&mut app, &script, Mode::Seated, time);
    assert!(body(&mut app).2, "a seated robot stays solid");
    hold(&mut app, &script, Mode::Idle, time);
    assert!(!body(&mut app).2, "a robot that stood up stays loose");
}
