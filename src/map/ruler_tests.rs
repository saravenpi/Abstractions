//! Map tests: the scale of a planet stands for the metres a pixel shows.

use std::f64::consts::PI;

use super::per_pixel;
use crate::map::level::WHOLE;

/// A whole planet, as high as the map, spans half its way around: its height is half the
/// equator. Twice as close, a pixel stands for half as much. A map with no size, or a level
/// that shows no planet, has no scale. This replaces the test of the scale of the 3D view,
/// which the map no longer has.
#[test]
fn a_pixel_stands_for_its_metres() {
    let radius = 6.0e6;
    let side = 720.0;
    let per = per_pixel(WHOLE, side, radius).unwrap();
    assert!((per * f64::from(side) - PI * radius).abs() < 1.0e-6);
    let close = per_pixel(2.0 * WHOLE, side, radius).unwrap();
    assert!((2.0 * close - per).abs() < 1.0e-9);
    assert_eq!(per_pixel(WHOLE, 0.0, radius), None);
    assert_eq!(per_pixel(WHOLE, side, 0.0), None);
}
