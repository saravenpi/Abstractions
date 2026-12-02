//! Tests of the deeds of flight: the wingsuit spread, the events of the ship read from the
//! seat, and what its instruments prove above the air.

use bevy::prelude::*;

use super::flight::{SOFT, aloft, deed_of, deeds_aloft, orbiting, ship, wings};
use super::rig::{app, home, level};
use crate::journey::deed::Deed;
use crate::player::Spread;
use crate::ship::{ShipEvent, ShipTelemetry, WarpState};
use crate::space::{Frame, Location, Travel};
use crate::universe::Universe;

/// Returns the instruments of a ship in the space of the home star, on a path whose lowest
/// point is `lowest` metres above the ground.
fn in_space(lowest: f64) -> ShipTelemetry {
    ShipTelemetry {
        frame: Frame::System(home().star),
        landed: false,
        apoapsis: Some(lowest.abs() + 9.0e5),
        periapsis: Some(lowest),
        ..default()
    }
}

/// Spread wings raise the deed; folding them does not.
#[test]
fn spreading_the_wingsuit_is_read() {
    let mut app = app();
    app.add_message::<Spread>().add_systems(Update, wings);
    let body = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(Spread { body, open: false });
    app.update();
    assert_eq!(level(&app, Deed::Wings), 0);
    app.world_mut().write_message(Spread { body, open: true });
    app.update();
    assert_eq!(level(&app, Deed::Wings), 1);
}

/// A lift-off and a soft landing count from the seat only; boarding and the warp always count,
/// and a hard landing never does.
#[test]
fn ship_events_are_read_from_the_seat() {
    let soft = ShipEvent::Touchdown {
        speed: SOFT - 1.0,
        damage: 0.0,
    };
    let hard = ShipEvent::Touchdown {
        speed: SOFT + 1.0,
        damage: 0.2,
    };
    assert_eq!(deed_of(&ShipEvent::Boarded, false), Some(Deed::Boarded));
    assert_eq!(deed_of(&ShipEvent::WarpEngaged, true), Some(Deed::Warp));
    assert_eq!(deed_of(&ShipEvent::Liftoff, true), Some(Deed::Liftoff));
    assert_eq!(deed_of(&ShipEvent::Liftoff, false), None);
    assert_eq!(deed_of(&soft, true), Some(Deed::SoftLanding));
    assert_eq!(deed_of(&soft, false), None);
    assert_eq!(deed_of(&hard, true), None);
    assert_eq!(deed_of(&ShipEvent::Left, true), None);
}

/// The system reads the events with the seat of the player.
#[test]
fn the_ship_tracker_raises_what_the_events_prove() {
    let mut app = app();
    app.add_message::<ShipEvent>().add_systems(Update, ship);
    app.insert_resource(Location {
        body: home(),
        travel: Travel::OnFoot,
    });
    app.world_mut().write_message(ShipEvent::Liftoff);
    app.update();
    assert_eq!(level(&app, Deed::Liftoff), 0);
    app.world_mut().resource_mut::<Location>().travel = Travel::InShip;
    app.world_mut().write_message(ShipEvent::Boarded);
    app.world_mut().write_message(ShipEvent::Liftoff);
    app.update();
    assert_eq!(
        (level(&app, Deed::Boarded), level(&app, Deed::Liftoff)),
        (1, 1)
    );
}

/// A path that clears the ground is an orbit; one that meets it, or one flown by the warp
/// drive, is not.
#[test]
fn an_orbit_clears_the_ground() {
    assert!(orbiting(&in_space(4.0e4)));
    assert!(!orbiting(&in_space(-2.0e3)));
    let warping = ShipTelemetry {
        warp: WarpState::Active(1.0e6),
        ..in_space(4.0e4)
    };
    assert!(!orbiting(&warping));
    assert!(!orbiting(&ShipTelemetry::default()));
}

/// Above the air the ship is in space; around another star it reached that star; on the ground
/// it proves nothing.
#[test]
fn the_instruments_say_where_the_ship_is() {
    let mut out = false;
    let none = deeds_aloft(&ShipTelemetry::default(), Some(home()), &mut out);
    assert_eq!(none, [None; 3]);
    let near = deeds_aloft(&in_space(-2.0e3), Some(home()), &mut out);
    assert_eq!(near, [Some(Deed::Space), None, None]);
    assert!(out);
    let orbit = deeds_aloft(&in_space(4.0e4), Some(home()), &mut out);
    assert_eq!(orbit[2], Some(Deed::Orbit));
    let mut far = home();
    far.star.sector += IVec3::X;
    let away = deeds_aloft(&in_space(-2.0e3), Some(far), &mut out);
    assert_eq!(away[1], Some(Deed::Star));
}

/// Coming home counts once the ship has been above the air and rests on the home planet again,
/// and only once per trip.
#[test]
fn coming_home_needs_a_trip_first() {
    let mut out = false;
    let rest = ShipTelemetry {
        frame: Frame::Surface(home()),
        ..default()
    };
    assert_eq!(deeds_aloft(&rest, Some(home()), &mut out), [None; 3]);
    deeds_aloft(&in_space(4.0e4), Some(home()), &mut out);
    let back = deeds_aloft(&rest, Some(home()), &mut out);
    assert_eq!(back[0], Some(Deed::Returned));
    assert_eq!(deeds_aloft(&rest, Some(home()), &mut out), [None; 3]);
}

/// The system writes what the instruments prove into the journey.
#[test]
fn the_instrument_tracker_raises_space_and_orbit() {
    let mut app = app();
    app.insert_resource(Universe::new(3))
        .insert_resource(in_space(4.0e4))
        .add_systems(Update, aloft);
    app.update();
    assert_eq!((level(&app, Deed::Space), level(&app, Deed::Orbit)), (1, 1));
    assert_eq!(
        (level(&app, Deed::Star), level(&app, Deed::Returned)),
        (0, 0)
    );
}
