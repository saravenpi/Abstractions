//! The door of the habitat of the home base in a session: a player who opens or closes it tells the
//! server once, and what the server tells sets the door here without being sent back. A host tells
//! the server the door it has as soon as the server welcomes it, so a door it opened before it
//! opened to LAN is open for the guests too; the server tells each guest on join.

use abstractions_net::wire::{ClientMsg, ServerMsg};
use bevy::prelude::*;

use super::link::{FromServer, Link, Receive, Role};
use crate::home::Door;

/// What the server knows of the door: whether it was last asked open.
#[derive(Resource, Debug, Default)]
pub struct DoorSync {
    /// The value last sent to or received from the server.
    known: bool,
    /// True once this machine, welcomed, said what its door is.
    told: bool,
}

/// Starts a link with the door the server has: shut. A player who joins shuts the door here and
/// hears from the server if it is open; a host whose door is open tells the server once welcomed.
fn reset(link: Res<Link>, mut sync: ResMut<DoorSync>, mut door: ResMut<Door>) {
    *sync = DoorSync::default();
    if matches!(link.role, Role::Join { .. }) {
        door.open = false;
    }
}

/// Sets the door as the server says another player left it.
fn receive(
    mut from: MessageReader<FromServer>,
    mut sync: ResMut<DoorSync>,
    mut door: ResMut<Door>,
) {
    for FromServer(msg) in from.read() {
        if let ServerMsg::Door(open) = msg {
            sync.known = *open;
            door.open = *open;
        }
    }
}

/// Run condition: the server welcomed this machine.
fn welcomed(link: Option<Res<Link>>) -> bool {
    link.is_some_and(|link| link.you.is_some())
}

/// Run condition: the server welcomed this machine, which has not said what its door is yet.
fn untold(link: Option<Res<Link>>, sync: Res<DoorSync>) -> bool {
    link.is_some_and(|link| link.you.is_some()) && !sync.told
}

/// Tells the server the door of a host as it is welcomed, open or not as it was left. A guest has
/// nothing to tell: the server tells it the door.
fn greet(mut link: ResMut<Link>, mut sync: ResMut<DoorSync>, door: Res<Door>) {
    sync.told = true;
    if link.role == Role::Host && door.open != sync.known {
        sync.known = door.open;
        link.send(ClientMsg::Door(door.open));
    }
}

/// Tells the server once when the player of this machine opened or closed the door.
fn send(mut link: ResMut<Link>, mut sync: ResMut<DoorSync>, door: Res<Door>) {
    if door.open != sync.known {
        sync.known = door.open;
        link.send(ClientMsg::Door(door.open));
    }
}

/// Registers the sharing of the door for networked sessions. Every system waits for [`Link`], so
/// single player runs none.
pub(super) fn plugin(app: &mut App) {
    let linked = resource_exists::<Link>;
    let door = resource_exists::<Door>;
    app.init_resource::<DoorSync>().add_systems(
        Update,
        (
            reset.run_if(resource_added::<Link>),
            receive
                .after(Receive)
                .run_if(linked)
                .run_if(on_message::<FromServer>),
            greet.run_if(linked).run_if(untold),
            send.run_if(linked)
                .run_if(welcomed)
                .run_if(resource_exists_and_changed::<Door>),
        )
            .chain()
            .run_if(door),
    );
}
