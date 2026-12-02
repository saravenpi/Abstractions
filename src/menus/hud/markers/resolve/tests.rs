//! Tests of the one resolver of marker places: a place on the streamed planet is the same real
//! point from the ground and from orbit, an anchor place goes to the frame of the planet and
//! back, and a far place keeps its offset.

use std::sync::Arc;

use bevy::math::DVec3;

use super::Resolver;
use crate::menus::MarkerPlace;
use crate::space::Frame;
use crate::universe::{PlanetSpec, Universe};
use crate::world::{Globe, Planet, spin};

/// Returns a universe, its home planet as the world streams it, and the spec of that planet.
fn home() -> (Universe, Planet, PlanetSpec) {
    let universe = Universe::new(7);
    let spec = universe.planet(universe.home());
    let planet = Planet {
        body: spec.id,
        globe: Arc::new(Globe::of(&spec)),
        day_seconds: spec.day_seconds,
    };
    (universe, planet, spec)
}

/// Returns the resolver of an anchor in `frame` over the streamed planet of `world` at `time`
/// seconds.
fn resolver<'a>(world: (&'a Universe, &'a Planet), frame: Frame, time: f64) -> Resolver<'a> {
    Resolver {
        frame: Some(frame),
        planet: Some(world.1),
        sky: Some((world.0, time)),
    }
}

/// A quarter of a day into the spin, a pin on the equator of the streamed planet is the same
/// real point from the surface frame and from the frame of the star: the point of the surface
/// frame, turned with the planet and moved to its place on its orbit, is the point of the system
/// frame. Both give the pin back in the frame of the planet.
#[test]
fn a_body_place_is_one_real_point_from_the_ground_and_from_orbit() {
    let (universe, planet, spec) = home();
    let time = spec.day_seconds * 0.25;
    let pin = DVec3::X * spec.radius;
    let place = MarkerPlace::Body(spec.id, pin);
    let ground = resolver((&universe, &planet), Frame::Surface(spec.id), time);
    let orbit = resolver((&universe, &planet), Frame::System(spec.id.star), time);
    let on_ground = ground.in_anchor(place).expect("the pin from the ground");
    let from_orbit = orbit.in_anchor(place).expect("the pin from orbit");
    assert_eq!(on_ground, pin);
    let centre = universe.planet_position(spec.id, time);
    let real = centre + spin(spec.day_seconds, time) * on_ground;
    assert!(from_orbit.distance(real) < 0.1, "{from_orbit} {real}");
    let unturned = centre + on_ground;
    assert!(from_orbit.distance(unturned) > spec.radius, "{from_orbit}");
    assert_eq!(ground.on_body(place, spec.id), Some(pin));
    assert_eq!(orbit.on_body(place, spec.id), Some(pin));
}

/// From the frame of the star, a point given in the anchor frame two radii over the streamed
/// planet goes to the turning frame of the planet, three radii from its centre, and back to the
/// same anchor point. On the planet itself the two frames are one.
#[test]
fn an_anchor_place_goes_to_the_body_frame_and_back() {
    let (universe, planet, spec) = home();
    let time = spec.day_seconds * 0.25;
    let orbit = resolver((&universe, &planet), Frame::System(spec.id.star), time);
    let centre = universe.planet_position(spec.id, time);
    let above = centre + DVec3::new(0.6, 0.0, 0.8) * spec.radius * 3.0;
    let found = orbit.on_ground(MarkerPlace::Anchor(above));
    let (body, at) = found.expect("over the planet");
    assert_eq!(body, spec.id);
    assert!((at.length() - 3.0 * spec.radius).abs() < 0.1, "{at}");
    assert_eq!(orbit.on_body(MarkerPlace::Anchor(above), spec.id), Some(at));
    let back = orbit.in_anchor(MarkerPlace::Body(body, at));
    let back = back.expect("back in the anchor frame");
    assert!(back.distance(above) < 0.1, "{back} {above}");
    let ground = Resolver::on(Some(Frame::Surface(spec.id)));
    let same = ground.on_ground(MarkerPlace::Anchor(at));
    assert_eq!(same, Some((spec.id, at)));
    assert_eq!(ground.in_anchor(MarkerPlace::Body(spec.id, at)), Some(at));
}

/// A place in the frame of the star, seen from the surface frame of the streamed planet a
/// quarter of a day into its spin, is the offset from the planet turned against the spin: the
/// sky turns over the ground.
#[test]
fn from_the_ground_a_far_place_turns_against_the_spin() {
    let (universe, planet, spec) = home();
    let time = spec.day_seconds * 0.25;
    let ground = resolver((&universe, &planet), Frame::Surface(spec.id), time);
    let point = DVec3::new(0.0, 1.0e9, 0.0);
    let far = point - universe.planet_position(spec.id, time);
    let place = MarkerPlace::Star(spec.id.star, point);
    let seen = ground.in_anchor(place).expect("the place from the ground");
    let wanted = spin(spec.day_seconds, time).inverse() * far;
    let slack = 1e-6 * wanted.length();
    assert!(seen.distance(wanted) < slack, "{seen} {wanted}");
    assert_eq!(ground.on_ground(place), None);
}

/// The place in the universe of a marker on a body keeps its offset from the centre of the body.
/// Without a universe nothing is placed across frames, and without a frame only a place on a
/// body resolves, onto that body alone.
#[test]
fn a_part_left_out_only_costs_the_answers_that_need_it() {
    let (universe, planet, spec) = home();
    let offset = DVec3::Z * spec.radius;
    let place = MarkerPlace::Body(spec.id, offset);
    let orbit = resolver((&universe, &planet), Frame::System(spec.id.star), 0.0);
    let centre = orbit.in_universe(MarkerPlace::Body(spec.id, DVec3::ZERO));
    let gap = orbit.in_universe(place).expect("the place") - centre.expect("the centre");
    assert!(gap.distance(offset) < 1e-3 * spec.radius, "{gap}");
    let bare = Resolver::on(None);
    assert_eq!(bare.on_body(place, spec.id), Some(offset));
    assert_eq!(bare.on_ground(MarkerPlace::Anchor(offset)), None);
    assert_eq!(bare.in_anchor(place), None);
    assert!(bare.in_universe(place).is_none());
    let unlinked = Resolver::on(Some(Frame::System(spec.id.star)));
    assert_eq!(unlinked.on_ground(MarkerPlace::Anchor(offset)), None);
}
