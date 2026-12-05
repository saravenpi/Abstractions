//! Computer tests: the lens of the map.

use bevy::math::Vec2;

use super::lens::{Lens, MAX_ZOOM};
use super::map::SIZE;

/// Returns true when two points are less than a thousandth apart.
fn close(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-3
}

/// The whole chart fills the map with north up, and a pixel maps back to its chart point
/// under any lens.
#[test]
fn the_lens_maps_chart_points_to_pixels_and_back() {
    let whole = Lens::default();
    assert_eq!(whole.to_map(Vec2::ZERO), Vec2::splat(SIZE * 0.5));
    assert_eq!(whole.to_map(Vec2::new(-1.0, 1.0)), Vec2::ZERO);
    assert_eq!(whole.to_map(Vec2::new(1.0, -1.0)), Vec2::splat(SIZE));
    let lens = Lens {
        zoom: 4.0,
        centre: Vec2::new(0.3, -0.5),
    };
    assert_eq!(lens.to_map(lens.centre), Vec2::splat(SIZE * 0.5));
    for point in [Vec2::ZERO, Vec2::new(0.4, -0.6), Vec2::new(-1.0, 1.0)] {
        assert!(close(lens.to_chart(lens.to_map(point)), point), "{point}");
    }
    let east = lens.to_map(Vec2::new(0.4, -0.5)) - lens.to_map(lens.centre);
    assert!(close(east, Vec2::new(0.1 * 4.0 * SIZE * 0.5, 0.0)));
}

/// Zooming in around a pixel keeps the chart point under that pixel, and zooming back out
/// ends on the whole chart.
#[test]
fn zooming_keeps_the_point_under_the_pointer() {
    let mut lens = Lens::default();
    for pixel in [
        Vec2::new(30.0, 200.0),
        Vec2::new(120.0, 120.0),
        Vec2::new(239.0, 1.0),
    ] {
        let held = lens.to_chart(pixel);
        let closer = lens.zoomed(pixel, 1.25);
        assert!(closer.zoom > lens.zoom);
        assert!(close(closer.to_map(held), pixel), "{pixel}");
        lens = closer;
    }
    for _ in 0..40 {
        lens = lens.zoomed(Vec2::new(10.0, 10.0), 1.25);
    }
    assert_eq!(lens.zoom, MAX_ZOOM);
    for _ in 0..40 {
        lens = lens.zoomed(Vec2::new(200.0, 50.0), 0.8);
    }
    assert_eq!(lens, Lens::default());
}

/// However far the chart is dragged, the map never shows past the edge of the chart, and
/// the whole chart cannot be dragged at all.
#[test]
fn panning_stops_at_the_edge_of_the_chart() {
    let whole = Lens::default().panned(Vec2::new(500.0, -300.0));
    assert_eq!(whole, Lens::default());
    let lens = Lens::default().zoomed(Vec2::splat(SIZE * 0.5), 4.0);
    let right = lens.panned(Vec2::new(60.0, 0.0));
    assert!(close(right.centre, Vec2::new(-0.125, 0.0)), "{right:?}");
    let far = lens.panned(Vec2::new(-9000.0, 9000.0));
    assert_eq!(far.centre, Vec2::new(0.75, 0.75));
    assert!(close(far.to_map(Vec2::new(1.0, 1.0)), Vec2::new(SIZE, 0.0)));
    let back = far.panned(Vec2::new(9000.0, -9000.0));
    assert_eq!(back.centre, Vec2::new(-0.75, -0.75));
    let wild = Lens {
        zoom: 900.0,
        centre: Vec2::new(7.0, -7.0),
    };
    let tamed = wild.clamped();
    assert_eq!(tamed.zoom, MAX_ZOOM);
    assert!(tamed.centre.abs().max_element() < 1.0);
}
