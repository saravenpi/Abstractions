//! Tests of a pin on the planet below seen from orbit: its mark stands on the real place of the
//! pin, turned with the planet, as it does from the ground.

use std::sync::Arc;

use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::aim::Around;
use crate::menus::hud::eye::{Eye, HudPose};
use crate::menus::{Marker, MarkerKind, MarkerPlace};
use crate::space::{Anchor, Clock, Frame};
use crate::universe::{PlanetSpec, Universe};
use crate::world::{Globe, Planet, spin};

/// Returns the eye two radii over the place a pin has turned to, looking down at the planet.
fn eye_over(spec: &PlanetSpec, centre: DVec3, turned: DVec3) -> Eye {
    let forward = -turned.normalize();
    Eye {
        anchor: Anchor {
            frame: Frame::System(spec.id.star),
            origin: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
            flat: false,
        },
        at: centre + turned * 3.0,
        forward,
        up: forward.any_orthonormal_vector(),
        body: None,
    }
}

/// Returns the waypoint marker that stands on the point `pin` of the planet `spec`.
fn pin_marker(spec: &PlanetSpec, pin: DVec3) -> Marker {
    Marker {
        kind: MarkerKind::Waypoint,
        place: MarkerPlace::Body(spec.id, pin),
        color: Color::WHITE,
        label: String::new(),
        owner: 0,
    }
}

/// Returns an app a quarter of a day into the spin of the home planet, the eye two radii over
/// the place a pin on its equator has turned to and looking down at it, and that pin.
fn above_a_pin() -> (App, Marker, f64) {
    let universe = Universe::new(7);
    let spec = universe.planet(universe.home());
    let clock = Clock {
        seconds: spec.day_seconds * 0.25,
    };
    let pin = DVec3::X * spec.radius;
    let turned = spin(spec.day_seconds, clock.seconds) * pin;
    let centre = universe.planet_position(spec.id, clock.seconds);
    let eye = eye_over(&spec, centre, turned);
    let marker = pin_marker(&spec, pin);
    let mut app = App::new();
    app.insert_resource(Planet {
        body: spec.id,
        globe: Arc::new(Globe::of(&spec)),
        day_seconds: spec.day_seconds,
    })
    .insert_resource(universe)
    .insert_resource(clock)
    .insert_resource(HudPose(Some(eye)));
    (app, marker, spec.radius)
}

/// From orbit, straight over the place a pin has turned to, the pin is dead ahead and two radii
/// away: the mark is not left where the pin stood before the planet turned.
#[test]
fn from_orbit_a_pin_stands_where_the_planet_turned_it() {
    let (mut app, marker, radius) = above_a_pin();
    let (dir, gap) = app
        .world_mut()
        .run_system_once(move |around: Around| around.seen(&marker))
        .expect("the reading")
        .expect("the pin is seen");
    assert!(dir.z < -0.999, "{dir}");
    assert!((gap - 2.0 * radius).abs() < 1.0, "{gap}");
}
