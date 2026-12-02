//! Where a marker is drawn on a chart: on the mark of its planet, its star or its galaxy when
//! the chart has one, and otherwise at its place in the universe, laid out as the chart lays
//! out its rows.

use bevy::math::{DVec3, Vec2};

use crate::computer::{Board, Dot, Line, Tab, Target, system_point};
use crate::menus::{Marker, MarkerPlace, Resolver};
use crate::space::UniPos;

/// Returns `offset` seen from above: east to the right and north up, as the charts draw it.
fn flat(offset: DVec3) -> Vec2 {
    Vec2::new(offset.x as f32, -offset.z as f32)
}

/// Returns the row the marker sits on in `lines`, when it stands on a body or star the chart shows.
pub fn row_of(marker: &Marker, lines: &[Line]) -> Option<usize> {
    let targets: &[Target] = match marker.place {
        MarkerPlace::Body(body, _) => &[
            Target::Body(body),
            Target::Star(body.star),
            Target::Galaxy(body.star.galaxy),
        ],
        MarkerPlace::Star(star, _) => &[Target::Star(star), Target::Galaxy(star.galaxy)],
        MarkerPlace::Anchor(_) => return None,
    };
    targets
        .iter()
        .find_map(|target| lines.iter().position(|line| line.target == *target))
}

/// Returns the chart point of the place `at` on the chart of `board`, with `span` metres a
/// chart unit on a far chart. A system is drawn around its star with the logarithm of the
/// distance, as [`system_point`] places it; far charts are drawn around the ship to scale.
pub fn chart_point(board: &Board, span: Option<f64>, at: UniPos) -> Option<Vec2> {
    if board.tab != Tab::System {
        return span.map(|span| flat(at - board.ship) / span as f32);
    }
    system_point(&board.lines, at)
}

/// What a chart is: its rows, its dots and the metres a chart unit stands for.
pub type Chart<'a> = (&'a Board, &'a [(Dot, Vec2)], Option<f64>);

/// Returns the chart point of `marker` on a chart: on the dot of the row it sits on, or at its
/// place in the universe as `places` gives it. A chart of a system or of stars draws a planet as
/// one dot, so a marker on a body the chart shows sits on that dot, wherever on the body it is.
pub fn place(marker: &Marker, (board, dots, span): Chart, places: &Resolver) -> Option<Vec2> {
    if let Some(row) = row_of(marker, &board.lines) {
        let dot = Dot::Row(row);
        return dots
            .iter()
            .find(|(other, _)| *other == dot)
            .map(|(_, at)| *at);
    }
    chart_point(board, span, places.in_universe(marker.place)?)
}
