//! Tests of client fauna ownership: the authority tie-break, lease expiry after a player leaves,
//! and the reset of remote creatures on a body switch or a disconnect.

use std::time::Duration;

use abstractions_net::ids::BodyId;
use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{Frame, ServerMsg};
use bevy::math::DVec3;
use bevy::prelude::App;
use bevy::time::TimeUpdateStrategy;

use super::FaunaNet;
use super::tests::{fauna_app, ground, linked, peer_robot, push_fauna, spawn_beasts};
use crate::fauna::RemoteFauna;
use crate::fauna::senses::Stance;
use crate::net::link::{Link, Script};
use crate::space::Location;

/// Authority tie-break keeps lower player ids when contested, yet adopts an unowned creature sent
/// by a higher player id without fighting.
#[test]
fn authority_tie_break_prefers_lowest_id_and_adopts_unowned_owner() {
    let mut app = fauna_app("tie");
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        0.11,
    )));
    let script = linked(&mut app);
    let (body, spot) = ground();
    let other_pos = spot + DVec3::new(8.0, 0.0, 0.0);
    spawn_beasts(&mut app, body, spot, 1);

    adopt(&mut app, &script, body, spot);

    push_fauna(&script, (PlayerId(5), 1.0), body, (900, 0), other_pos);
    push_fauna(&script, (PlayerId(5), 1.0), body, (20, 0), other_pos);
    app.update();
    assert_first_round(&app);

    contest(&script, body, spot);
    app.update();
    assert_tie_break(&app, spot);
}

/// Player 1 takes `(900, 0)` from player 5, and player 4 beats player 6 for `(20, 0)`.
fn contest(script: &Script, body: BodyId, spot: DVec3) {
    push_fauna(
        script,
        (PlayerId(1), 1.1),
        body,
        (900, 0),
        spot + DVec3::Z * 4.0,
    );
    push_fauna(
        script,
        (PlayerId(4), 1.1),
        body,
        (20, 0),
        spot + DVec3::Z * 6.0,
    );
    push_fauna(
        script,
        (PlayerId(6), 1.2),
        body,
        (20, 0),
        spot + DVec3::Z * 99.0,
    );
}

/// Player 5 adopts the unowned creature `(900, 0)` from its robot, and owns it afterwards.
fn adopt(app: &mut App, script: &Script, body: BodyId, spot: DVec3) {
    let robot = peer_robot(PlayerId(5), Frame::Surface(body), spot);
    script
        .lock()
        .unwrap()
        .events
        .push_back(ClientEvent::Datagram(robot));
    app.update();
    assert!(app.world().resource::<FaunaNet>().owned.contains(&(900, 0)));
}

/// Checks the first contest: player 5 keeps `(900, 0)`, and the creature `(20, 0)` it does not own
/// is drawn.
fn assert_first_round(app: &App) {
    assert!(
        app.world()
            .resource::<RemoteFauna>()
            .get((900, 0))
            .is_none()
    );
    assert!(app.world().resource::<RemoteFauna>().get((20, 0)).is_some());
    assert!(app.world().resource::<FaunaNet>().owned.contains(&(900, 0)));
}

/// Checks who owns the two contested creatures after the tie-break, and where the second one is
/// drawn.
fn assert_tie_break(app: &App, spot: DVec3) {
    let net = app.world().resource::<FaunaNet>();
    assert!(!net.owned.contains(&(900, 0)));
    assert_eq!(
        (net.owners[&(900, 0)].owner, net.owners[&(20, 0)].owner),
        (PlayerId(1), PlayerId(4))
    );
    let remote = app.world().resource::<RemoteFauna>();
    assert_eq!(remote.get((900, 0)).unwrap().stance, Stance::Threaten);
    assert!(
        remote
            .get((20, 0))
            .unwrap()
            .pos
            .distance(spot + DVec3::Z * 6.0)
            < 1e-2
    );
}

/// A departing player's left message and an expired lease both release remote ownership cleanly.
#[test]
fn leave_and_lease_expiry_release_ownership() {
    let mut app = fauna_app("lease");
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        0.10,
    )));
    let script = linked(&mut app);
    let (body, spot) = ground();
    push_fauna(&script, (PlayerId(1), 1.0), body, (30, 0), spot);
    push_fauna(&script, (PlayerId(2), 1.0), body, (31, 0), spot);
    app.update();
    assert_eq!(app.world().resource::<RemoteFauna>().targets.len(), 2);

    script
        .lock()
        .unwrap()
        .events
        .push_back(ClientEvent::Message(ServerMsg::Left(PlayerId(1))));
    app.update();
    assert!(app.world().resource::<RemoteFauna>().get((30, 0)).is_none());
    assert!(app.world().resource::<RemoteFauna>().get((31, 0)).is_some());

    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        0.80,
    )));
    app.update();
    assert!(app.world().resource::<RemoteFauna>().get((31, 0)).is_none());
}

/// Switching bodies or disconnecting clears all remote creature targets.
#[test]
fn body_switch_and_disconnect_clear_remote_fauna() {
    let mut app = fauna_app("clear");
    let script = linked(&mut app);
    let (body, spot) = ground();
    let other_body = BodyId {
        index: body.index ^ 1,
        ..body
    };

    push_fauna(&script, (PlayerId(2), 1.0), body, (40, 0), spot);
    app.update();
    assert!(app.world().resource::<RemoteFauna>().get((40, 0)).is_some());

    app.world_mut().resource_mut::<Location>().body = other_body;
    app.update();
    assert!(app.world().resource::<RemoteFauna>().targets.is_empty());

    push_fauna(&script, (PlayerId(2), 2.0), other_body, (41, 0), spot);
    app.update();
    assert!(app.world().resource::<RemoteFauna>().get((41, 0)).is_some());

    app.world_mut().remove_resource::<Link>();
    app.update();
    assert!(app.world().resource::<RemoteFauna>().targets.is_empty());
}
