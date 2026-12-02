//! The state of the 3D view of space: whether it is shown instead of the flat chart, its
//! camera and the goal the camera eases to, the level it was framed for and the row its focus
//! follows.

use bevy::prelude::*;

use super::eye::Eye;
use super::tune::{ALONE, BACK, FARTHEST, FRAME, GALAXY, INSIDE, SYSTEM};
use crate::computer::{Board, Line, MapView, Tab, Target, selected};
use crate::map::level::Level;
use crate::map::nav::{Place, Stop};
use crate::map::surface::Surface;
use crate::space::Location;
use crate::universe::{BodyId, Universe, system_reach};

/// The 3D view of space.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    /// True while the charts are shown in 3D, false for the flat charts.
    pub on: bool,
    /// The camera as it is drawn.
    pub eye: Eye,
    /// The camera it eases to.
    pub goal: Eye,
    /// The level the camera was framed for, or nothing when it must be framed anew.
    pub shown: Option<Place>,
    /// The level the zoom asks for and how it opens, taken the same frame.
    pub want: Option<Stop>,
    /// The row the focus follows, until the picture is moved by hand.
    pub led: Option<Target>,
    /// The selection last seen, to tell when it changes.
    pub last: Option<Target>,
    /// Where the pointer was last seen with the right button held on the map.
    pub held: Option<Vec2>,
    /// Metres from its focus past which the camera leaves the level shown, which its rows fade
    /// toward, or nothing for the universe.
    pub leave: Option<f64>,
}

impl Default for Orbit {
    /// Returns the view shown, not framed yet.
    fn default() -> Self {
        Self {
            on: true,
            eye: Eye::default(),
            goal: Eye::default(),
            shown: None,
            want: None,
            led: None,
            last: None,
            held: None,
            leave: None,
        }
    }
}

/// Returns the level the chart of `board` shows, for a ship at `location`.
pub fn place(board: &Board, location: Option<&Location>) -> Place {
    let ship = location.map(|at| at.body.star).unwrap_or_default();
    Place::shown(Level::Chart, (board.tab, board.inside), ship)
}

/// Returns the distances of the camera under which the view goes into `place` from the level
/// around it and past which it comes out of it, in metres, or nothing for the universe and
/// for a place the universe does not know.
pub fn span(place: Place, universe: &Universe) -> Option<(f64, f64)> {
    match place {
        Place::System(star) => {
            let reach = system_reach(&universe.star(star)?);
            Some((SYSTEM.0 * reach, SYSTEM.1 * reach))
        }
        Place::Galaxy(galaxy) => {
            let radius = universe.galaxy(galaxy)?.radius;
            Some((GALAXY.0 * radius, GALAXY.1 * radius))
        }
        Place::Planet(_) | Place::Universe => None,
    }
}

/// Returns the camera that frames the rows of `board`: looking at its star on a system chart
/// and at the row nearest the ship on the others, from far enough to hold every row, and
/// never from past `leave`, the distance at which the view comes out of the level.
pub fn framed(board: &Board, eye: Eye, leave: Option<f64>) -> Eye {
    let star = |line: &&Line| matches!(line.target, Target::Star(_));
    let near = |a: &&Line, b: &&Line| a.distance.total_cmp(&b.distance);
    let centre = match board.tab {
        Tab::System => board.lines.iter().find(star).or(board.lines.first()),
        _ => board.lines.iter().min_by(near),
    };
    let focus = centre.map_or(board.ship, |line| line.at);
    let far = board.lines.iter().map(|line| line.at.distance(focus));
    let alone = ALONE[board.tab as usize];
    let dist = (FRAME * far.fold(0.0, f64::max)).max(alone);
    let most = leave.map_or(FARTHEST, |leave| INSIDE * leave);
    Eye {
        focus,
        dist: dist.min(most),
        ..eye
    }
}

/// Returns the camera that looks at the planet `body` of `board` from [`BACK`] of its radii,
/// or nothing when the chart has no such row.
pub fn beside(board: &Board, eye: Eye, body: BodyId) -> Option<Eye> {
    let index = board
        .lines
        .iter()
        .position(|line| line.target == Target::Body(body))?;
    let radius = board.worlds.get(index)?.as_ref()?.radius;
    Some(Eye {
        focus: board.lines[index].at,
        dist: BACK * radius,
        ..eye
    })
}

/// What says which level the chart shows.
type Shown<'w> = (Res<'w, Board>, Option<Res<'w, Location>>);

/// Frames the chart when its level is not the one the camera was framed for, once its rows
/// are there: beside the planet the map just came out of, when it is a row of this system, or
/// else the whole level. A view not framed yet, or back from a planet, starts on its goal.
pub(super) fn frame(
    (board, location): Shown,
    universe: Option<Res<Universe>>,
    mut surface: ResMut<Surface>,
    mut orbit: ResMut<Orbit>,
) {
    let place = place(&board, location.as_deref());
    let back = surface
        .left
        .filter(|body| place == Place::System(body.star));
    if (orbit.shown == Some(place) && back.is_none()) || board.stale || board.lines.is_empty() {
        return;
    }
    surface.left = None;
    let leave = universe.and_then(|universe| span(place, &universe));
    let near = back.and_then(|body| beside(&board, orbit.goal, body));
    orbit.goal = near.unwrap_or_else(|| framed(&board, orbit.goal, leave.map(|(_, leave)| leave)));
    orbit.shown = Some(place);
    if let Some(body) = back {
        orbit.led = Some(Target::Body(body));
    }
    if orbit.eye.dist <= 0.0 || near.is_some() {
        orbit.eye = orbit.goal;
    }
}

/// Keeps the focus on the selected row: a new selection leads the focus, which then follows
/// its row as it moves on its orbit, until the picture is moved by hand.
pub(super) fn follow(board: Res<Board>, view: Res<MapView>, mut orbit: ResMut<Orbit>) {
    if !(board.is_changed() || view.is_changed()) {
        return;
    }
    let row = selected(&board, &view).and_then(|index| board.lines.get(index));
    let now = row.map(|line| line.target);
    if now != orbit.last {
        (orbit.last, orbit.led) = (now, now);
    }
    let led = orbit.led;
    let at = board.lines.iter().find(|line| Some(line.target) == led);
    if let Some(at) = at.map(|line| line.at).filter(|at| orbit.goal.focus != *at) {
        orbit.goal.focus = at;
    }
}

/// Moves the camera toward its goal.
pub(super) fn ease(time: Res<Time>, mut orbit: ResMut<Orbit>) {
    if orbit.eye != orbit.goal {
        orbit.eye = orbit.eye.eased(orbit.goal, time.delta_secs());
    }
}

#[cfg(test)]
#[path = "orbit_tests.rs"]
mod tests;
