//! Tests of the deeds of places and company: a world counts once it is walked on, a moon and
//! another planet are told apart, and the map, a pin, a flown course and other players are read.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::places::{company, course, flown, map, pins, session, walk};
use super::rig::{app, home, level, moon, neighbour};
use crate::computer::RouteStatus;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::map::Places;
use crate::net::{Players, Session};
use crate::saves::Pin;
use crate::space::{Anchor, Frame, Location, Travel};
use crate::universe::{BodyId, Universe};

/// Puts the robot of `app` on foot on `body`, with the ground of `body` under it.
fn stand(app: &mut App, body: BodyId) {
    app.insert_resource(Location {
        body,
        travel: Travel::OnFoot,
    });
    app.insert_resource(Anchor {
        frame: Frame::Surface(body),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    });
}

/// Walking on the home planet counts one world and neither a moon nor another planet. A moon
/// and a neighbour planet each raise their own deed, once.
#[test]
fn worlds_walked_on_count_once_each() {
    let mut app = app();
    app.insert_resource(Universe::new(3))
        .add_systems(Update, walk);
    stand(&mut app, home());
    app.update();
    app.update();
    assert_eq!(level(&app, Deed::Worlds), 1);
    assert_eq!((level(&app, Deed::Moon), level(&app, Deed::Planet)), (0, 0));
    stand(&mut app, moon());
    app.update();
    assert_eq!((level(&app, Deed::Moon), level(&app, Deed::Planet)), (1, 0));
    stand(&mut app, neighbour());
    app.update();
    app.update();
    assert_eq!(level(&app, Deed::Planet), 1);
    assert_eq!(level(&app, Deed::Worlds), 3);
}

/// A world seen from the seat of the ship, or from the ground of another one, is not walked on.
#[test]
fn a_world_flown_over_is_not_walked_on() {
    let mut app = app();
    app.insert_resource(Universe::new(3))
        .add_systems(Update, walk);
    stand(&mut app, moon());
    app.world_mut().resource_mut::<Location>().travel = Travel::InShip;
    app.update();
    assert_eq!(level(&app, Deed::Worlds), 0);
    stand(&mut app, moon());
    app.world_mut().resource_mut::<Anchor>().frame = Frame::Surface(home());
    app.update();
    assert_eq!(level(&app, Deed::Worlds), 0);
}

/// The system that runs when the map opens raises its deed, and a pin of the player raises
/// the pin deed.
#[test]
fn the_map_and_a_pin_are_read() {
    let mut app = app();
    app.init_resource::<Places>()
        .add_systems(Update, (map, pins));
    app.update();
    assert_eq!((level(&app, Deed::Map), level(&app, Deed::Pin)), (1, 0));
    let mut places = app.world_mut().resource_mut::<Places>();
    places.pins.push(Pin::default());
    app.update();
    assert_eq!(level(&app, Deed::Pin), 1);
}

/// A course counts once the autopilot flies it, not while it is idle.
#[test]
fn a_flown_course_is_read() {
    assert!(!flown(RouteStatus::Idle));
    assert!(flown(RouteStatus::Climbing) && flown(RouteStatus::Spooling));
    let mut app = app();
    app.insert_resource(RouteStatus::Idle)
        .add_systems(Update, course);
    app.update();
    assert_eq!(level(&app, Deed::Course), 0);
    app.insert_resource(RouteStatus::Aligning(40));
    app.update();
    assert_eq!(level(&app, Deed::Course), 1);
}

/// The players of a world count this player once, whether or not the list names them.
#[test]
fn company_counts_this_player_once() {
    let list = |ids: &[u32]| -> Vec<(u32, String)> {
        ids.iter().map(|id| (*id, format!("p{id}"))).collect()
    };
    assert_eq!(company(&[], None), 1);
    assert_eq!(company(&list(&[2]), Some(1)), 2);
    assert_eq!(company(&list(&[1, 2]), Some(1)), 2);
    assert_eq!(company(&list(&[1, 2, 3, 4]), Some(1)), 4);
}

/// Alone, nothing of the friends branch moves. In a shared world the world counts as shared
/// and the players are counted.
#[test]
fn a_shared_world_is_read() {
    let mut app = app();
    app.init_resource::<Session>()
        .init_resource::<Players>()
        .add_systems(Update, session);
    app.update();
    assert_eq!(
        (level(&app, Deed::Shared), level(&app, Deed::Company)),
        (0, 0)
    );
    app.insert_resource(Session::Hosting {
        lan_address: "10.0.0.2:7777".to_string(),
        key: "7F3A-91C2-0B5E".to_string(),
    });
    app.update();
    assert_eq!(
        (level(&app, Deed::Shared), level(&app, Deed::Company)),
        (1, 1)
    );
    app.insert_resource(Players(vec![(2, "Ada".to_string())]));
    app.update();
    assert_eq!(level(&app, Deed::Company), 2);
    assert!(app.world().resource::<Progress>().done.is_empty());
}
