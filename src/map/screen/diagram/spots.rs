//! Where the rows of a level are on the square map, in pixels, and which one a click selects.

use bevy::prelude::*;

use super::lanes::Lane;
use super::small::COMET_SIZE;
use super::system;
use crate::computer::{Dot, FILL, Lens, Line, SIZE, Tab, chart, to_map};
use crate::map::screen::desk::Scope;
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

/// Returns the lane a click at `pointer` picks on a map `side` pixels wide: the first comet
/// whose disc the pointer is on or within [`REACH`] of, else the first belt whose band the
/// pointer is on. A comet wins over a belt it lies in, as it is the smaller target.
pub fn lane_hit(lanes: &[Lane], (lens, side): (Lens, f32), pointer: Vec2) -> Option<usize> {
    let chart = lens.to_chart(to_map(pointer, side));
    let on_comet = |lane: &Lane| {
        let gap = pixel(lens, side, lane.at).distance(pointer);
        gap <= 0.5 * COMET_SIZE + REACH
    };
    let on_belt = |lane: &Lane| (lane.radii.0..=lane.radii.1).contains(&chart.length());
    let comet = lanes
        .iter()
        .position(|lane| lane.swarm.is_none() && on_comet(lane));
    comet.or_else(|| {
        lanes
            .iter()
            .position(|lane| lane.swarm.is_some() && on_belt(lane))
    })
}

/// Returns the row and the belt or comet under the pointer on the map, each by its index.
/// Nothing is under the pointer off the map or while the map is dragged, so a press that is
/// let go without a drag still finds the body it was pressed on. A row wins over a lane.
pub fn under(scope: &Scope) -> (Option<usize>, Option<usize>) {
    if !scope.over || scope.dragged {
        return (None, None);
    }
    let view = (scope.lens, scope.side);
    let on = (&scope.spots[..], &scope.widths[..]);
    let row = hit(on, view, scope.at);
    let lane = match row {
        Some(_) => None,
        None => lane_hit(&scope.lanes, view, scope.at),
    };
    (row, lane)
}

#[cfg(test)]
#[path = "spots_tests.rs"]
mod tests;
