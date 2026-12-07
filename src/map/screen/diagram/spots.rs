//! Where the rows of a level are on the square map, in pixels, and which one a click selects.

use bevy::prelude::*;

use super::system;
use crate::computer::{Dot, FILL, Lens, Line, SIZE, Tab, chart};
use crate::space::UniPos;

/// Pixels around the edge of a disc within which the pointer is still on it.
pub const REACH: f32 = 8.0;

/// The shares of the reach of a chart of far things its distance rings are drawn at.
pub const RINGS: [f32; 3] = [1.0 / 3.0, 2.0 / 3.0, 1.0];

/// Returns where each row of `lines` is drawn on the chart of `tab`, from -1 to 1 on both
/// axes with north up: the diagram of a system, or the stars and the galaxies seen from above
/// around the ship at `ship`.
pub fn spots(tab: Tab, lines: &[Line], ship: UniPos) -> Vec<Vec2> {
    if tab == Tab::System {
        return system::layout(lines);
    }
    let mut spots = vec![Vec2::ZERO; lines.len()];
    for (dot, at) in chart(tab, lines, ship) {
        if let Dot::Row(index) = dot {
            spots[index] = at;
        }
    }
    spots
}

/// Returns the radius in chart units of each distance ring of a chart of far things.
pub fn rings() -> [f32; 3] {
    RINGS.map(|share| share * FILL)
}

/// Returns the pixel of a map `side` pixels wide that the chart point `at` is drawn at
/// through `lens`.
pub fn pixel(lens: Lens, side: f32, at: Vec2) -> Vec2 {
    lens.to_map(at) / SIZE * side
}

/// Returns where the square sheet the chart is drawn on lies in a `chart` container through
/// `lens` at scale `side`: its left and top offset, then its pixel side, keeping the sheet square
/// so orbits stay circular while using the full container width and height.
pub fn sheet(lens: Lens, side: f32, chart: Vec2) -> (Vec2, f32) {
    let size = lens.zoom * side;
    let corner = Vec2::new(1.0 + lens.centre.x, 1.0 - lens.centre.y);
    (0.5 * (chart - size * corner), size)
}

/// Returns the row a click at `pointer` selects on a map `side` pixels wide: the one whose
/// disc, `widths` pixels wide, is nearest under the pointer or within [`REACH`] of it. A
/// click on bare map selects nothing.
pub fn hit(
    (spots, widths): (&[Vec2], &[f32]),
    (lens, side): (Lens, f32),
    pointer: Vec2,
) -> Option<usize> {
    let gap = |(index, at): (usize, &Vec2)| {
        let reach = 0.5 * widths.get(index).copied().unwrap_or(0.0) + REACH;
        let gap = pixel(lens, side, *at).distance(pointer);
        (gap <= reach).then_some((index, gap - reach))
    };
    let near = spots.iter().enumerate().filter_map(gap);
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

#[cfg(test)]
#[path = "spots_tests.rs"]
mod tests;
