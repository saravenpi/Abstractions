//! The one continuous zoom of the 3D view: the wheel alone goes from the universe into a
//! galaxy, into a system and down to the flat map of a planet, and back out. The camera does
//! not move when the level changes, only the rows drawn do. The zoom goes into the ball under
//! the pointer first, else into the row the camera looks at. A planet opens whole, turned to
//! the side the camera saw.

use bevy::prelude::*;

use super::eye::Eye;
use super::orbit::{Orbit, place, span};
use super::tune::{AIMED, LAND};
use crate::computer::{Board, Dot, Line, MapView, Target};
use crate::map::geo::to_chart;
use crate::map::level::{WHOLE, framed};
use crate::map::nav::{Nav, Place, Stop};
use crate::map::sight::Sight;
use crate::space::{Clock, Location, UniPos};
use crate::universe::{PlanetSpec, Universe, turn};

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

/// Returns the distance of the camera `eye` to its focus under which the view goes into the
/// row `index` of `board`: the distance [`under`] gives, but measured from the camera to the
/// row, so a ball off the focus that the zoom aims at is gone into once it is as near.
fn closer(
    board: &Board,
    (index, line): (usize, &Line),
    eye: &Eye,
    universe: &Universe,
) -> Option<f64> {
    let seen = eye.camera().distance(line.at).max(1.0);
    Some(under(board, (index, line), universe)? * eye.dist / seen)
}

/// Returns how the flat map of the planet `spec`, whose centre is at `at`, opens when the zoom
/// goes into it from `eye` at `time` seconds: the whole planet, centred on the ground the
/// camera looked down on, so the ball becomes the map of its own face.
pub fn landing(eye: &Eye, at: UniPos, spec: &PlanetSpec, time: f64) -> Sight {
    let seen = turn(spec.day_seconds, time).inverse() * (eye.camera() - at);
    framed(Sight {
        zoom: WHOLE,
        centre: to_chart(seen),
    })
}

/// Returns the row under the pointer, when it is not the place the chart is of.
fn pointed<'a>(board: &'a Board, view: &MapView, here: Place) -> Option<(usize, &'a Line)> {
    let Some(Dot::Row(index)) = view.hover.filter(|_| view.over) else {
        return None;
    };
    let line = board.lines.get(index)?;
    (Place::of(line.target) != here).then_some((index, line))
}

/// What says which level the chart shows, and the time of the universe.
type Shown<'w> = (
    Res<'w, Board>,
    Option<Res<'w, Location>>,
    Option<Res<'w, Clock>>,
);

/// Asks for another level when the zoom passed the edge of the one shown, see [`decide`], and
/// keeps the distance the level is left at for the fade. The row gone into leads the focus,
/// so the camera settles on it.
pub(super) fn shift(
    (board, location, clock): Shown,
    (universe, view): (Option<Res<Universe>>, Res<MapView>),
    mut orbit: ResMut<Orbit>,
) {
    let here = place(&board, location.as_deref());
    let Some(universe) = universe.filter(|_| orbit.shown == Some(here) && !board.stale) else {
        return;
    };
    let goal = orbit.goal;
    let row = pointed(&board, &view, here).or_else(|| aimed(&board.lines, &goal, here));
    let near = row.and_then(|row| {
        Some((
            Place::of(row.1.target),
            closer(&board, row, &goal, &universe)?,
        ))
    });
    let leave = span(here, &universe).map(|(_, leave)| leave);
    if orbit.leave != leave {
        orbit.leave = leave;
    }
    let Some(want) = decide(here, goal.dist, near, leave) else {
        return;
    };
    let time = clock.map_or(0.0, |clock| clock.seconds);
    let world = row.and_then(|(index, line)| Some((line.at, board.worlds.get(index)?.as_ref()?)));
    let lens = world.map(|(at, spec)| landing(&goal, at, spec, time));
    let lens = lens.filter(|_| matches!(want, Place::Planet(_)));
    orbit.want = Some(Stop { place: want, lens });
    if Some(want) != here.parent() {
        orbit.led = row.map(|(_, line)| line.target);
    }
}

/// Shows the level the zoom asked for. The camera stays where it is, so the zoom goes on
/// through the change. The flat map of a planet is another picture: coming back from it frames
/// the system again, beside that planet.
pub(super) fn travel(mut nav: Nav, mut orbit: ResMut<Orbit>) {
    let Some(stop) = orbit.want else {
        return;
    };
    orbit.want = None;
    orbit.shown = (!matches!(stop.place, Place::Planet(_))).then_some(stop.place);
    nav.go(stop);
}

#[cfg(test)]
#[path = "shift_tests.rs"]
mod tests;
