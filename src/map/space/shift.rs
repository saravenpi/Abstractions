//! The one continuous zoom of the 3D view: the wheel alone goes from the universe into a
//! galaxy, into a system and down to the flat map of a planet, and back out. The camera does
//! not move when the level changes, only the rows drawn do.

use bevy::prelude::*;

use super::eye::Eye;
use super::orbit::{Orbit, place, span};
use super::tune::{AIMED, LAND};
use crate::computer::{Board, Line, Target};
use crate::map::nav::{Nav, Place, Stop};
use crate::space::Location;
use crate::universe::Universe;

/// Returns the row the camera looks at: the nearest to its focus, when it is within a share of
/// the distance of the camera and is not the place the chart is of.
pub fn aimed<'a>(lines: &'a [Line], eye: &Eye, here: Place) -> Option<(usize, &'a Line)> {
    let away = |line: &Line| line.at.distance(eye.focus);
    let rows = lines.iter().enumerate();
    let near = rows.min_by(|(_, a), (_, b)| away(*a).total_cmp(&away(*b)))?;
    let inside = away(near.1) < AIMED * eye.dist && Place::of(near.1.target) != here;
    inside.then_some(near)
}

/// Returns the level the view goes to from `here` with its camera `dist` metres from its
/// focus: out to the level around past `leave`, or into `near`, a place and the distance under
/// which the view goes into it.
pub fn decide(
    here: Place,
    dist: f64,
    near: Option<(Place, f64)>,
    leave: Option<f64>,
) -> Option<Place> {
    if leave.is_some_and(|leave| dist > leave) {
        return here.parent();
    }
    near.filter(|(_, under)| dist < *under)
        .map(|(place, _)| place)
}

/// Returns the distance under which the view goes into the row `index` of `board`: a few radii
/// of a planet, and what [`span`] says of a star and of a galaxy.
fn under(board: &Board, (index, line): (usize, &Line), universe: &Universe) -> Option<f64> {
    match line.target {
        Target::Body(_) => {
            let world = board.worlds.get(index)?.as_ref()?;
            Some(LAND * world.radius)
        }
        target => span(Place::of(target), universe).map(|(enter, _)| enter),
    }
}

/// What says which level the chart shows.
type Shown<'w> = (Res<'w, Board>, Option<Res<'w, Location>>);

/// Asks for another level when the zoom passed the edge of the one shown, see [`decide`]. The
/// row gone into leads the focus, so the camera settles on it.
pub(super) fn shift(
    (board, location): Shown,
    universe: Option<Res<Universe>>,
    mut orbit: ResMut<Orbit>,
) {
    let here = place(&board, location.as_deref());
    let Some(universe) = universe.filter(|_| orbit.shown == Some(here) && !board.stale) else {
        return;
    };
    let goal = orbit.goal;
    let row = aimed(&board.lines, &goal, here);
    let near = row.and_then(|row| Some((Place::of(row.1.target), under(&board, row, &universe)?)));
    let leave = span(here, &universe).map(|(_, leave)| leave);
    let Some(want) = decide(here, goal.dist, near, leave) else {
        return;
    };
    orbit.want = Some(want);
    if Some(want) != here.parent() {
        orbit.led = row.map(|(_, line)| line.target);
    }
}

/// Shows the level the zoom asked for. The camera stays where it is, so the zoom goes on
/// through the change. The flat map of a planet is another picture: coming back from it frames
/// the system again.
pub(super) fn travel(mut nav: Nav, mut orbit: ResMut<Orbit>) {
    let Some(place) = orbit.want else {
        return;
    };
    orbit.want = None;
    orbit.shown = (!matches!(place, Place::Planet(_))).then_some(place);
    nav.go(Stop { place, lens: None });
}

#[cfg(test)]
#[path = "shift_tests.rs"]
mod tests;
