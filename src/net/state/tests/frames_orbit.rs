//! Frame conversion of a ship on a circular orbit: sent around its planet and drawn a little in
//! the past, it stays where the planet carries it.

use abstractions_net::jitter::Buffer;
use abstractions_net::wire;
use bevy::math::DVec3;

use super::frames::{at, snap, wired, world};
use crate::net::state::frame::{Place, velocity};
use crate::universe::PlanetSpec;

/// Returns where a ship on a circular orbit 1.5 radii from the centre of `spec` is `time`
/// seconds in, and how fast it goes, relative to the planet in star axes.
fn orbit(spec: &PlanetSpec, time: f64) -> (DVec3, DVec3) {
    let radius = 1.5 * spec.radius;
    let speed = (spec.mu() / radius).sqrt();
    let (sin, cos) = (speed / radius * time).sin_cos();
    let along = DVec3::new(-sin, 0.0, cos);
    (DVec3::new(cos, 0.0, sin) * radius, along * speed)
}

/// A ship in orbit is sent around its planet and drawn 100 ms in the past, yet within 1 m of
/// where it was then relative to the planet, which moves kilometres per second.
#[test]
fn an_orbiting_ship_keeps_to_its_planet() {
    let (_, spec, mut bodies) = world();
    let star = Place::System(spec.id.star);
    let mut buffer = Buffer::<()>::new(0.05);
    for step in 0..90 {
        let time = 5000.0 + f64::from(step) / 30.0;
        let (rel, vel) = orbit(&spec, time);
        let truth = at(spec.position(time) + rel, velocity(&spec, time) + vel);
        let frame = bodies.choose((star, truth.pos), false, time, None).unwrap();
        assert_eq!(frame, wire::Frame::Around(spec.id));
        let wire = bodies.convert(truth, star, frame.into(), time).unwrap();
        let body = wired(frame, wire.pos, wire.vel);
        buffer.push(snap(time, body.position, body.velocity), time);
        let Some(view) = buffer.sample(time).filter(|_| step > 10) else {
            continue;
        };
        assert!(time - view.time > 0.099);
        let seen = at(view.position, DVec3::ZERO);
        let drawn = bodies.convert(seen, frame.into(), star, time).unwrap();
        let off = (drawn.pos - spec.position(time)).distance(orbit(&spec, view.time).0);
        assert!(off < 1.0, "{off} m off the orbit");
    }
}
