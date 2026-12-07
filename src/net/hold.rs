//! The hold of the ship in a session: once the server welcomed this machine and its ship is in
//! the world, the ship claims the hold it had, or a new one, and the server tells everyone which
//! hold is whose ship. The slots of the holds then sync as the slots of chests do.

use abstractions_net::wire::{ClientMsg, ServerMsg, ShipAct, ShipEvent};
use bevy::prelude::*;

use super::link::{FromServer, Link, Receive};
use crate::craft::chest::hold::Holds;
use crate::ship::Ship;

/// Forgets the holds of the ships of an earlier session as a new link starts.
fn reset(mut holds: ResMut<Holds>) {
    holds.others.clear();
    holds.claimed = false;
}

/// Run condition: the server welcomed this machine and its ship has not claimed its hold yet.
fn unclaimed(link: Option<Res<Link>>, holds: Option<Res<Holds>>) -> bool {
    link.is_some_and(|link| link.you.is_some()) && holds.is_some_and(|holds| !holds.claimed)
}

/// Claims the hold of the ship from the server: the one it had, or a new one when it had none.
fn claim(mut link: ResMut<Link>, mut holds: ResMut<Holds>) {
    holds.claimed = true;
    link.send(ClientMsg::Ship(ShipAct::Hold(holds.own.unwrap_or(0))));
}

/// Learns from the server which hold is whose ship, this player's own among them.
fn receive(mut from: MessageReader<FromServer>, link: Res<Link>, mut holds: ResMut<Holds>) {
    for FromServer(msg) in from.read() {
        let ServerMsg::Ship(ShipEvent::Hold { ship, id }) = msg else {
            continue;
        };
        match Some(*ship) == link.you {
            true => holds.own = Some(*id),
            false => {
                holds.others.insert(*ship, *id);
            }
        }
    }
}

/// Registers the claim and the news of the holds. Every system waits for [`Link`], so single
/// player runs none.
pub(super) fn plugin(app: &mut App) {
    let linked = resource_exists::<Link>;
    app.add_systems(
        Update,
        (
            reset.run_if(resource_added::<Link>),
            receive
                .after(Receive)
                .run_if(linked)
                .run_if(on_message::<FromServer>),
            claim
                .run_if(linked)
                .run_if(unclaimed)
                .run_if(any_with_component::<Ship>),
        )
            .chain()
            .run_if(resource_exists::<Holds>),
    );
}
