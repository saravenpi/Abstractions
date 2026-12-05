//! Rejoining while a friend flies our ship: the ship is given up to the friend, not kept as a frozen copy.

use abstractions_net::wire::Seat;

use super::fleet::ship_app;
use super::stage::{YOU, frame_at};
use crate::net::state::track::Remotes;
use crate::ship::Fleet;
use crate::sim::PlayerId;

/// A player who joins with a fresh fleet while a friend sits at the controls of its ship hands the
/// ship over to the friend's records, where 0.18.0 kept it active, parked and frozen.
#[test]
fn a_ship_a_friend_flies_is_given_up_on_rejoin() {
    let (mut app, _script, _, _) = ship_app("fleet-rejoin");
    app.world_mut()
        .resource_mut::<Remotes>()
        .sit(YOU, PlayerId(7), Seat::Pilot);
    frame_at(&mut app, 500.0);
    let fleet = app.world().resource::<Fleet>();
    assert_eq!(fleet.active, None);
    assert!(fleet.yield_local);
}
