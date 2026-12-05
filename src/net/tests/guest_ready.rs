//! The wait of a guest against a scripted server: held only by a game that joined, ready once the
//! dug ground and the others arrived or the wait ran out, and gone when the guest leaves.

use std::sync::{Arc, Mutex};

use abstractions_net::io::ClientEvent;
use abstractions_net::log::Changes;
use abstractions_net::wire::ServerMsg;
use bevy::prelude::*;

use super::rig::{app, push, run, scripted, welcome};
use crate::net::join::open;
use crate::net::link::{Link, Role, Script, Source, Wire};
use crate::net::{GuestReady, LeaveSession};

/// Returns an app joined to a scripted server whose welcome names Lin, and its script.
fn guest(tag: &str) -> (App, Script) {
    let mut app = app(tag);
    let script = scripted(&mut app);
    let hello = welcome(9, Changes::default(), None);
    push(&script, ClientEvent::Message(ServerMsg::Welcome(hello)));
    run(&mut app, 2);
    (app, script)
}

/// A guest holds the wait from its welcome, with Lin there and no ground yet; a host welcomed by
/// its own server holds none.
#[test]
fn only_a_guest_waits() {
    let (joined, _) = guest("ready-guest");
    let ready = joined.world().resource::<GuestReady>();
    assert!(!ready.digs && !ready.players);
    assert_eq!(ready.waiting_for(), Some("dug ground"));
    let mut host = app("ready-host");
    let script: Script = Arc::new(Mutex::new(Wire::default()));
    let link = Link::over(Source::Script(script.clone()), Role::Host);
    let world = host.world_mut();
    open(&mut world.commands(), link);
    world.flush();
    let hello = welcome(9, Changes::default(), None);
    push(&script, ClientEvent::Message(ServerMsg::Welcome(hello)));
    run(&mut host, 2);
    assert!(!host.world().contains_resource::<GuestReady>());
}

/// The first pong after the welcome brings the dug ground in, the first batch of state the others:
/// with both, the guest is ready before the wait runs out.
#[test]
fn a_guest_is_ready_with_both() {
    let (mut app, script) = guest("ready-both");
    let pong = ServerMsg::Pong {
        id: 0,
        sent: 0.0,
        clock: 1234.5,
    };
    push(&script, ClientEvent::Message(pong));
    run(&mut app, 2);
    let ready = app.world().resource::<GuestReady>();
    assert!(ready.digs && !ready.players);
    assert_eq!(ready.waiting_for(), Some("other players"));
    assert!(!ready.ready(ready.since));
    push(&script, ClientEvent::Datagram(Vec::new()));
    run(&mut app, 1);
    let ready = app.world().resource::<GuestReady>();
    assert!(ready.digs && ready.players);
    assert_eq!(ready.waiting_for(), None);
    assert!(ready.ready(ready.since));
}

/// A guest alone in the world waits for nothing but the ground, and one that got nothing plays
/// anyway once the wait ran out.
#[test]
fn the_wait_runs_out() {
    let alone = GuestReady::new(true, 5.0);
    assert!(alone.players && !alone.digs);
    let ready = GuestReady::new(false, 5.0);
    assert!(!ready.ready(14.9));
    assert!(ready.ready(15.0));
    assert!(ready.ready(15.0));
    assert_eq!(ready.waiting_for(), Some("dug ground"));
}

/// Leaving the server drops the wait with the link.
#[test]
fn leaving_drops_the_wait() {
    let (mut app, _) = guest("ready-leave");
    assert!(app.world().contains_resource::<GuestReady>());
    app.world_mut().write_message(LeaveSession);
    for _ in 0..20 {
        run(&mut app, 1);
        if !app.world().contains_resource::<Link>() {
            break;
        }
    }
    assert!(!app.world().contains_resource::<Link>());
    assert!(!app.world().contains_resource::<GuestReady>());
}
