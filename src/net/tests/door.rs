//! The door of the habitat in a session: a host that opened it before it opened to LAN tells the
//! server once it is welcomed, and a guest tells nothing until it moves the door.

use std::sync::{Arc, Mutex};

use abstractions_net::log::PlayerId;
use abstractions_net::wire::ClientMsg;
use bevy::prelude::*;

use crate::home::Door;
use crate::net::door::plugin;
use crate::net::link::{FromServer, Link, Role, Script, Source, Wire};

/// Returns an app with the door sharing, a door left `open` and a scripted link of `role` that the
/// server has not welcomed yet, and its script.
fn app(role: Role, open: bool) -> (App, Script) {
    let script: Script = Arc::new(Mutex::new(Wire::default()));
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<FromServer>()
        .insert_resource(Door {
            open,
            ..Door::default()
        })
        .insert_resource(Link::over(Source::Script(script.clone()), role))
        .add_plugins(plugin);
    app.update();
    (app, script)
}

/// Returns the door messages the game sent.
fn doors(script: &Script) -> Vec<bool> {
    let sent = script.lock().unwrap().sent.clone();
    sent.into_iter()
        .filter_map(|msg| match msg {
            ClientMsg::Door(open) => Some(open),
            _ => None,
        })
        .collect()
}

/// Lets the server welcome the link as player 3, and runs two frames.
fn welcome(app: &mut App) {
    app.world_mut().resource_mut::<Link>().you = Some(PlayerId(3));
    app.update();
    app.update();
}

/// A host whose door is open says so once, as soon as the server welcomes it, and not before.
#[test]
fn a_host_tells_its_open_door_once_welcomed() {
    let (mut app, script) = app(Role::Host, true);
    assert!(doors(&script).is_empty());
    welcome(&mut app);
    assert_eq!(doors(&script), [true]);
    assert!(app.world().resource::<Door>().open);
}

/// A host with its door shut and a guest say nothing, and the guest's door starts shut.
#[test]
fn a_shut_door_and_a_guest_tell_nothing() {
    let (mut host, told) = app(Role::Host, false);
    welcome(&mut host);
    assert!(doors(&told).is_empty());
    let role = Role::Join {
        address: "friends.example:24650".to_string(),
        expected: None,
    };
    let (mut guest, heard) = app(role, true);
    welcome(&mut guest);
    assert!(doors(&heard).is_empty());
    assert!(!guest.world().resource::<Door>().open);
}
