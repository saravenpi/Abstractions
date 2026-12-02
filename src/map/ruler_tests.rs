//! Map tests: the scale of the 3D view and of a planet stands for the metres a pixel shows.

use std::f64::consts::PI;

use super::per_pixel;
use crate::computer::SIZE;
use crate::map::level::{Level, WHOLE};
use crate::map::space::Orbit;

/// In 3D a pixel of a map as high as the map units is the metres of a map unit at the focus,
/// and half that on a map twice as high. A whole planet, as high as the map, spans half its way
/// around: its height is half the equator. A map with no size has no scale.
#[test]
fn a_pixel_stands_for_its_metres() {
    let mut orbit = Orbit::default();
    orbit.eye.dist = 1.0e9;
    let metres = orbit.eye.metres();
    assert_eq!(
        per_pixel(Level::Chart, (&orbit, WHOLE), SIZE, 0.0),
        Some(metres)
    );
    assert_eq!(
        per_pixel(Level::Chart, (&orbit, WHOLE), 2.0 * SIZE, 0.0),
        Some(0.5 * metres)
    );
    let radius = 6.0e6;
    let side = 720.0;
    let per = per_pixel(
        Level::Planet(Default::default()),
        (&orbit, WHOLE),
        side,
        radius,
    )
    .unwrap();
    assert!((per * f64::from(side) - PI * radius).abs() < 1.0e-6);
    assert_eq!(per_pixel(Level::Chart, (&orbit, WHOLE), 0.0, 0.0), None);
}
