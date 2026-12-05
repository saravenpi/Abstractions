//! A ring of the diagram: the orbit of a planet or a ring of distance, drawn as one unbroken
//! thin line. It is a round of short filled rectangles that overlap, two pixels thick so that
//! a turned one never thins out to nothing between two pixels. It has no border.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

/// Rectangles a ring is drawn with.
pub const SEGMENTS: usize = 96;

/// How much longer than its share of the circle a rectangle is, so that neighbours overlap.
const OVERLAP: f32 = 1.4;

/// Thickness of the line in pixels.
const THICK: f32 = 2.0;

/// Returns the rectangle `index` of a ring, counted from the east: on the circle of its box,
/// turned along it, in `color`. Its length is a share of the box, so the ring stays whole as
/// the diagram zooms.
fn segment(index: usize, color: Color) -> impl Bundle {
    let angle = TAU * index as f32 / SEGMENTS as f32;
    let (sin, cos) = angle.sin_cos();
    let length = 50.0 * TAU / SEGMENTS as f32 * OVERLAP;
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(50.0 + 50.0 * cos),
        top: percent(50.0 - 50.0 * sin),
        width: percent(length),
        height: px(THICK),
        margin: UiRect {
            left: percent(-0.5 * length),
            top: px(-0.5 * THICK),
            ..default()
        },
        ..default()
    };
    let turn = UiTransform::from_rotation(Rot2::radians(-angle - FRAC_PI_2));
    (node, turn, BackgroundColor(color))
}

/// Returns the share of the sheet, in percent, where the box of a ring of `radius` chart
/// units around the middle starts, and how wide the box is.
pub fn frame(radius: f32) -> (f32, f32) {
    ((0.5 - 0.5 * radius) * 100.0, radius * 100.0)
}

/// Returns a ring `radius` chart units around the middle of the sheet, in `color`.
pub fn ring(radius: f32, color: Color) -> impl Bundle {
    let (corner, side) = frame(radius);
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(corner),
        top: percent(corner),
        width: percent(side),
        height: percent(side),
        ..default()
    };
    let parts = (0..SEGMENTS).map(move |index| segment(index, color));
    (node, Children::spawn(SpawnIter(parts)))
}

#[cfg(test)]
#[path = "ring_tests.rs"]
mod tests;
