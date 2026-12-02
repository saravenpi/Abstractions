//! Tests of the holes the blades leave bare: a dig on the planet near a tile clears the blades in its hole
//! and nowhere else, and a dig on another planet or far away clears nothing.

use bevy::math::DVec3;

use super::Cropped;
use super::clear::{blocked, holes};
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::DigStamp;

/// Sea level radius of the test planet in metres.
const RADIUS: f64 = 6000.0;

/// Returns a hole of `radius` metres dug on `planet` in unit direction `dir`.
fn dug(planet: BodyId, dir: DVec3, radius: f32) -> DigStamp {
    DigStamp {
        planet,
        dir: dir.to_array(),
        radius,
        depth: 1.5,
    }
}

/// A hole dug on the planet next to a tile is kept for it, one on another planet or a kilometre away is not,
/// and a blade stands neither in the hole nor fails to stand just past its rim.
#[test]
fn blades_leave_holes_bare() {
    let here = BodyId::default();
    let there = BodyId {
        index: here.index + 1,
        ..here
    };
    let centre = DVec3::X;
    let aside = |metres: f64| (centre + DVec3::Z * (metres / RADIUS)).normalize();
    let stamps = [
        dug(here, aside(2.0), 3.0),
        dug(there, aside(2.0), 3.0),
        dug(here, aside(1000.0), 3.0),
    ];
    let mut bare = Vec::new();
    holes(&stamps, here, (centre, RADIUS), &mut bare);
    assert_eq!(bare.len(), 1, "{bare:?}");
    let globe = Globe::new(1, RADIUS, 9.81);
    let cropped = Cropped(bare);
    let at = |metres: f64| aside(metres) * RADIUS;
    assert!(blocked(at(2.0), (&[], &cropped), &globe));
    assert!(blocked(at(4.5), (&[], &cropped), &globe));
    assert!(!blocked(at(5.5), (&[], &cropped), &globe));
}
