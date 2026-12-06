//! The session part of the loading cover: a guest of a server waits for the dug ground and the
//! other players, a host or a game alone waits for nothing.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::ready::{PARTS, Parts, Readiness, ready_to_show, waiting_for};
use crate::net::GuestReady;

/// Returns the parts the readiness reads from `world`, its ground long settled.
fn parts_of(world: &mut World) -> Parts {
    let read = |readiness: Readiness| readiness.parts(u32::MAX);
    world.run_system_once(read).expect("the readiness reads")
}

/// A guest of a server holds the cover on "Joining the session" until it has the dug ground and
/// the other players; a host or a game alone holds nothing back.
#[test]
fn a_guest_waits_for_the_session() {
    let mut world = World::new();
    world.insert_resource(Time::<Real>::default());
    assert_eq!(parts_of(&mut world), [true; PARTS.len()]);
    world.insert_resource(GuestReady::new(false, 0.0));
    let parts = parts_of(&mut world);
    assert!(!ready_to_show(parts));
    assert_eq!(waiting_for(parts), Some("Joining the session"));
    world.resource_mut::<GuestReady>().digs = true;
    assert!(!ready_to_show(parts_of(&mut world)));
    world.resource_mut::<GuestReady>().players = true;
    assert_eq!(parts_of(&mut world), [true; PARTS.len()]);
}

/// A guest whose wait ran out plays anyway: the session part holds.
#[test]
fn a_guest_plays_once_the_wait_runs_out() {
    let mut world = World::new();
    world.insert_resource(Time::<Real>::default());
    world.insert_resource(GuestReady::new(false, -60.0));
    assert_eq!(parts_of(&mut world), [true; PARTS.len()]);
}
