//! The rounded cut of a picture and the frame of a picture in a panel: inside the rounded box a
//! pixel is whole, past a corner it is gone, the frame shows the backdrop only there, and the
//! frame never takes the pointer.

use bevy::prelude::*;

use super::backdrop_frame::{backdrop_frame, frame_alpha};
use super::rounded::{RoundedImage, inside_rounded};
use super::theme;

/// The size of the box of the tests, in pixels.
const SIZE: Vec2 = Vec2::new(160.0, 120.0);

/// The middle and the middle of each side are inside, the very corner is outside, and a point
/// on the curve of a corner is half covered.
#[test]
fn the_cut_keeps_the_middle_and_drops_the_corners() {
    let radius = theme::RADIUS_M;
    assert_eq!(inside_rounded(SIZE * 0.5, SIZE, radius), 1.0);
    for side in [
        Vec2::new(1.0, 60.0),
        Vec2::new(80.0, 1.0),
        Vec2::new(159.0, 60.0),
    ] {
        assert_eq!(inside_rounded(side, SIZE, radius), 1.0, "{side}");
    }
    for corner in [
        Vec2::ZERO,
        Vec2::new(160.0, 0.0),
        SIZE,
        Vec2::new(0.0, 120.0),
    ] {
        assert_eq!(inside_rounded(corner, SIZE, radius), 0.0, "{corner}");
    }
    let curve = Vec2::splat(radius) - Vec2::splat(radius / 2f32.sqrt());
    let half = inside_rounded(curve, SIZE, radius);
    assert!((half - 0.5).abs() < 1.0e-3, "{half}");
    assert_eq!(inside_rounded(Vec2::new(1.0, 1.0), SIZE, 0.0), 1.0);
}

/// The frame shows the backdrop where the picture is cut away, at a corner, and nothing where
/// the picture shows, in the middle.
#[test]
fn the_frame_shows_only_past_the_corners() {
    let radius = theme::RADIUS_L;
    assert_eq!(frame_alpha(inside_rounded(Vec2::ZERO, SIZE, radius)), 1.0);
    assert_eq!(frame_alpha(inside_rounded(SIZE * 0.5, SIZE, radius)), 0.0);
}

/// The frame never takes the pointer, so the map under it keeps its clicks.
#[test]
fn the_frame_takes_no_pointer() {
    let mut world = World::new();
    let frame = world.spawn(backdrop_frame()).id();
    assert_eq!(world.get::<Pickable>(frame), Some(&Pickable::IGNORE));
}

/// The window of the material is the node around its centre, its radius in x.
#[test]
fn the_window_is_the_node_on_the_screen() {
    let (window, radius) = RoundedImage::window(Vec2::new(100.0, 50.0), Vec2::new(40.0, 20.0), 8.0);
    assert_eq!(window, Vec4::new(80.0, 40.0, 120.0, 60.0));
    assert_eq!(radius.x, 8.0);
}
