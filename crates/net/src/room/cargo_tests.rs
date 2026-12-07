//! Tests of ship holds in the room: a claim places a hold once and tells everyone, a known hold
//! is kept, a joiner learns every hold, and no player places or breaks a hold as a chest.

use super::kit::{hello, join, messages, room};
use super::map_tests::pair;
use crate::chest::{HOLD_SLOTS, PlaceableKind};
use crate::host::{Host, Outbox};
use crate::ids::BodyId;
use crate::log::PlayerId;
use crate::wire::{ChestAct, ChestEvent, ClientMsg, ServerMsg, ShipAct, ShipEvent};

/// Returns the message that says the hold of the ship of `ship` is prop `id`.
fn told(ship: u32, id: u64) -> ServerMsg {
    ServerMsg::Ship(ShipEvent::Hold {
        ship: PlayerId(ship),
        id,
    })
}

/// A ship with no hold gets a new one, placed for everyone; claiming it again keeps it.
#[test]
fn claim_places_a_hold_once() {
    let (mut room, ada, bob, mut out) = pair();
    room.message(ada, ClientMsg::Ship(ShipAct::Hold(0)), 101.0, &mut out);
    let seen = messages(&out, bob);
    let placed = seen.iter().find_map(|msg| match msg {
        ServerMsg::Chest(ChestEvent::Placed(prop)) => Some(prop.clone()),
        _ => None,
    });
    let prop = placed.expect("the hold is placed for everyone");
    assert_eq!(
        (prop.kind, prop.slots.len()),
        (PlaceableKind::Hold, HOLD_SLOTS)
    );
    assert!(seen.contains(&told(1, prop.id)));
    out.clear();
    let again = ClientMsg::Ship(ShipAct::Hold(prop.id));
    room.message(ada, again, 101.5, &mut out);
    assert_eq!(messages(&out, bob), vec![told(1, prop.id)]);
}

/// A player who joins after a claim is told the hold of that ship.
#[test]
fn joiner_learns_the_holds() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let ada = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    room.message(ada, ClientMsg::Ship(ShipAct::Hold(0)), 100.5, &mut out);
    out.clear();
    let cyd = join(&mut room, 3, hello("Cyd", 3), 101.0, &mut out);
    assert!(messages(&out, cyd).contains(&told(1, 1)));
}

/// A hold is neither placed nor broken through the acts of a chest.
#[test]
fn chest_acts_leave_holds_alone() {
    let (mut room, ada, bob, mut out) = pair();
    let place = ChestAct::Place {
        body: BodyId::default(),
        dir: [0.0, 1.0, 0.0],
        yaw: 0.0,
        kind: PlaceableKind::Hold,
    };
    room.message(ada, ClientMsg::Chest(place), 101.0, &mut out);
    assert!(messages(&out, bob).is_empty());
    room.message(ada, ClientMsg::Ship(ShipAct::Hold(0)), 101.2, &mut out);
    out.clear();
    let smash = ClientMsg::Chest(ChestAct::Break { id: 1 });
    room.message(bob, smash, 101.4, &mut out);
    assert!(messages(&out, ada).is_empty());
}
