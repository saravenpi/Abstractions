//! The passenger seat gives the ship nothing: with the same keys held that steer it from the
//! pilot seat, a passenger moves no control, no lever and no drive.

use bevy::prelude::*;

use super::helm::{cockpit, steer};
use crate::ship::body::Ship;
use crate::ship::flight::Controls;
use crate::ship::{Fleet, piloting};
use crate::sim::PlayerId;

/// Returns the ship of `app`.
fn ship(app: &mut App) -> Ship {
    let mut ships = app.world_mut().query::<&Ship>();
    ships.single(app.world()).expect("one ship").clone()
}

/// In the pilot seat the held forward key pushes the nose down. In the passenger seat of a
/// friend's ship the same key asks nothing: every control is let go, the warp is not asked for,
/// and the ship keeps its lever, its assist and its drive. Back in the pilot seat the key
/// steers again.
#[test]
fn a_passenger_gives_the_ship_no_input() {
    let mut app = cockpit();
    app.init_resource::<Fleet>();
    let (_, pushed) = steer(&mut app, 5);
    assert!(pushed > 0.99);
    let before = ship(&mut app);
    app.world_mut().resource_mut::<Fleet>().riding = Some(PlayerId(7));
    let (helm, held) = steer(&mut app, 5);
    assert_eq!((helm.controls, held), (Controls::default(), 0.0));
    assert!(!helm.warp);
    assert_eq!(ship(&mut app), before);
    app.world_mut().resource_mut::<Fleet>().riding = None;
    let (_, back) = steer(&mut app, 5);
    assert!(back > 0.99);
}

/// The systems that fly the ship of this machine run for a pilot and out of a session, and
/// stop for a passenger, whose ship is moved from the records of its pilot.
#[test]
fn the_flight_systems_stop_for_a_passenger() {
    let mut world = World::new();
    let asked = |world: &mut World| world.run_system_cached(piloting).expect("a condition");
    assert!(asked(&mut world));
    world.init_resource::<Fleet>();
    assert!(asked(&mut world));
    world.resource_mut::<Fleet>().riding = Some(PlayerId(7));
    assert!(!asked(&mut world));
}
