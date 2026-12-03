//! The lines of the 3D view, drawn as rows of points: the orbit of each planet around its star
//! and of each moon around its planet, through where the body is now, and the course from the
//! ship to where it leads.

use std::f64::consts::TAU;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::draw::hide;
use super::eye::Eye;
use super::layer::{CourseDot, RingDot, faint};
use super::orbit::Orbit;
use super::tune::{COURSE, EDGE, POINT, RING, RING_POINTS, RINGS};
use crate::computer::{Board, Destination, Line, Tab, Target, spot, target_position};
use crate::space::{Clock, UniPos};
use crate::universe::Universe;

/// An orbit: its centre and the arm from the centre to the body on it, in metres.
pub type Ring = (UniPos, DVec3);

/// Returns what `target` orbits: the planet of a moon, the star of a planet, nothing else.
pub fn parent(target: Target) -> Option<Target> {
    match target {
        Target::Body(body) if body.is_moon() => Some(Target::Body(body.planet())),
        Target::Body(body) => Some(Target::Star(body.star)),
        _ => None,
    }
}

/// Returns the orbit of the body of `line` on a chart of `lines`, when what it orbits is a row
/// too and the orbit is neither too small nor too large to draw from `eye`.
pub fn ring(line: &Line, lines: &[Line], eye: &Eye) -> Option<Ring> {
    let around = parent(line.target)?;
    let centre = lines.iter().find(|other| other.target == around)?.at;
    let arm = line.at - centre;
    let (_, per) = eye.project(centre)?;
    let radius = arm.length() * per;
    (RING.0..RING.1).contains(&radius).then_some((centre, arm))
}

/// Returns the point of the orbit `ring` at `step` of its points, counted from the body: the
/// arm turned around the axis of the orbits.
pub fn point((centre, arm): Ring, step: usize) -> UniPos {
    let (sin, cos) = (TAU * step as f64 / RING_POINTS as f64).sin_cos();
    let turned = DVec3::new(arm.x * cos - arm.z * sin, arm.y, arm.x * sin + arm.z * cos);
    centre + turned
}

/// Shows the square of a line at `at` when the camera sees it, or hides it.
fn dot(node: &mut Mut<Node>, eye: &Eye, at: Option<UniPos>) {
    let seen = at.and_then(|at| eye.project(at));
    match seen.filter(|(point, _)| point.abs().max_element() < EDGE) {
        Some((point, _)) => {
            node.set_if_neq(spot(point, Vec2::splat(-0.5 * POINT), Vec2::splat(POINT)));
        }
        None => hide(node),
    }
}

/// Draws the orbits of a system chart, when the camera or the rows changed. They fade with
/// the rows of the system as the zoom carries the camera out of it.
pub(super) fn rings(
    orbit: Res<Orbit>,
    board: Res<Board>,
    mut dots: Query<(&RingDot, &mut Node, &mut BackgroundColor)>,
    mut found: Local<Vec<Ring>>,
) {
    if !(orbit.is_changed() || board.is_changed()) {
        return;
    }
    found.clear();
    let system = board.tab == Tab::System;
    let lines = board.lines.iter().filter(|_| system);
    found.extend(
        lines
            .filter_map(|line| ring(line, &board.lines, &orbit.eye))
            .take(RINGS),
    );
    let tint = BackgroundColor(faint().with_alpha(0.4 * orbit.eye.fade(orbit.leave)));
    for (RingDot(index), mut node, mut fill) in &mut dots {
        fill.set_if_neq(tint);
        let ring = found.get(index / RING_POINTS).copied();
        let at = ring.map(|ring| point(ring, index % RING_POINTS));
        dot(&mut node, &orbit.eye, at);
    }
}

/// What says where the course leads: the course, and the universe at its time.
type Bound<'w> = (
    Option<Res<'w, Destination>>,
    Option<Res<'w, Universe>>,
    Option<Res<'w, Clock>>,
);

/// Returns where the course leads: the row of its target, or its place in the universe.
fn end(board: &Board, (course, universe, clock): &Bound) -> Option<UniPos> {
    let target = course.as_ref()?.0?;
    let row = board.lines.iter().find(|line| line.target == target);
    row.map(|line| line.at)
        .or_else(|| target_position(universe.as_ref()?, target, clock.as_ref()?.seconds))
}

/// Draws the course as a row of points from the ship to where it leads, when the camera, the
/// rows or the course changed.
pub(super) fn course(
    orbit: Res<Orbit>,
    board: Res<Board>,
    bound: Bound,
    mut dots: Query<(&CourseDot, &mut Node)>,
) {
    let set = bound.0.as_ref().is_some_and(|course| course.is_changed());
    if !(orbit.is_changed() || board.is_changed() || set) {
        return;
    }
    let way = end(&board, &bound).map(|end| end - board.ship);
    for (CourseDot(index), mut node) in &mut dots {
        let share = (index + 1) as f64 / (COURSE + 1) as f64;
        let at = way.map(|way| board.ship + way * share);
        dot(&mut node, &orbit.eye, at);
    }
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
