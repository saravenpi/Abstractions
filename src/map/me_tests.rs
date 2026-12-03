//! Tests of where the map puts the player: on the ground, and in orbit over the streamed planet.

use std::sync::Arc;

use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::Me;
use crate::ship::Ship;
use crate::space::{Anchor, Clock, Frame, Location, Travel};
use crate::universe::{PlanetSpec, Universe};
use crate::world::{Globe, Planet, spin};

/// Returns an app with the player seated in the ship at `ship`, in the frame of the star of the
/// home planet, `time` seconds into the universe, with the home planet streamed.
fn seated(universe: Universe, spec: &PlanetSpec, ship: DVec3, time: f64) -> App {
    let frame = Frame::System(spec.id.star);
    let planet = Planet {
        body: spec.id,
        globe: Arc::new(Globe::of(spec)),
        day_seconds: spec.day_seconds,
    };
    let anchor = Anchor {
        frame,
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    };
    let location = Location {
        body: spec.id,
        travel: Travel::InShip,
    };
    let mut app = App::new();
    app.insert_resource(universe)
        .insert_resource(Clock { seconds: time })
        .insert_resource(planet)
        .insert_resource(anchor)
        .insert_resource(location);
    app.world_mut()
        .spawn(Ship::at_rest(frame, ship, DQuat::IDENTITY));
    app
}

/// In orbit, seated, a quarter of a day into the spin, three radii over the home planet: the
/// map has the player over the planet, at the point of the ship turned into the frame of the
/// planet, which the ground spot alone leaves out.
#[test]
fn in_orbit_the_map_has_the_player_over_the_planet() {
    let universe = Universe::new(7);
    let spec = universe.planet(universe.home());
    let time = spec.day_seconds * 0.25;
    let centre = universe.planet_position(spec.id, time);
    let ship = centre + DVec3::X * spec.radius * 3.0;
    let mut app = seated(universe, &spec, ship, time);
    let (spot, over) = app
        .world_mut()
        .run_system_once(|me: Me| (me.spot(), me.over()))
        .expect("the place of the player");
    assert_eq!(spot, None);
    let (body, at) = over.expect("over the planet");
    assert_eq!(body, spec.id);
    let wanted = spin(spec.day_seconds, time).inverse() * (ship - centre);
    assert!(at.distance(wanted) < 1.0, "{at} {wanted}");
}
