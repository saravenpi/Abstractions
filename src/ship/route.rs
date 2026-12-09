//! Flying a route: steering onto the course, asking for the warp drive and ending on arrival.

mod align;
#[cfg(test)]
mod align_tests;
mod ascent;
#[cfg(test)]
mod ascent_tests;
mod block;
#[cfg(test)]
mod block_tests;
mod cancel;
#[cfg(test)]
mod cool_tests;
mod course;
#[cfg(test)]
mod departure_tests;
mod done;
#[cfg(test)]
mod done_tests;
#[cfg(test)]
mod drift_tests;
mod goal;
#[cfg(test)]
mod goal_tests;
mod handoff;
#[cfg(test)]
mod loop_tests;
#[cfg(test)]
mod lost_tests;
#[cfg(test)]
mod margin_tests;
pub(super) mod prefetch;
#[cfg(test)]
mod prefetch_tests;
pub(super) mod shell;
#[cfg(test)]
mod shell_tests;
#[cfg(test)]
mod spool_tests;
mod steer;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
mod tier_tests;
mod tune;

#[cfg(test)]
pub(super) use align::{led, spool};
use ascent::climb;
use block::{aligned, blocker};
pub(super) use cancel::{halt, halting, on_cancel};
pub(super) use done::finish;
pub(super) use goal::ARRIVAL;
use steer::{arrive, climbing, mark, recover, steer};

use bevy::math::DVec3;
use bevy::prelude::*;

use super::board::{Fleet, piloting};
use super::body::Ship;
use super::flight::Controls;
use super::helm::Helm;
use super::pilot::{Autopilot, Phase};
use super::sim::Cosmos;
use super::sky::Skies;
use super::steer::{aim, plot};
use super::warp::Warp;
use super::wells::Well;
use crate::computer::{Block, Destination, Engage, RouteStatus, Target, ship_position};
use crate::space::{Frame, Location, Travel};

/// Returns what the autopilot does next, and whether it asks to switch the warp drive.
fn next(ship: &Ship, blocked: bool, aligned: bool) -> (Phase, bool) {
    match ship.warp {
        Warp::Active { .. } => (Phase::Cruising, false),
        Warp::Spooling { .. } => (Phase::Spooling, false),
        Warp::Off if blocked => (Phase::Waiting, false),
        Warp::Off => (
            if aligned {
                Phase::Spooling
            } else {
                Phase::Aligning
            },
            aligned,
        ),
    }
}

/// Returns the destination `to` metres from `pos` as a body with a lock sphere and no pull.
fn beacon(pos: DVec3, to: DVec3, lock: f64) -> Well {
    Well {
        pos: pos + to,
        vel: DVec3::ZERO,
        mu: 0.0,
        radius: lock,
        lock,
        hill: lock,
    }
}

/// Turns the ship onto the course to a destination `to` metres away with a lock sphere of
/// `lock` metres, asks for the drive once the nose is on the course and still, and returns what
/// the autopilot is doing.
///
/// Once the drive spools or runs the heading is locked: no stick, no spin. A body in the way is
/// not steered round in warp: the leg flies to a point beside it and the drive drops out there,
/// and the next leg starts from it. A course that the heading no longer reaches drops the drive
/// out too, and the ship aligns again before it warps. While the drive is locked the pilot
/// keeps the controls.
pub(super) fn hold(
    ship: &mut Ship,
    (helm, way): (&mut Helm, &mut Option<(Frame, DVec3)>),
    wells: &[Well],
    (to, lock, skip): (DVec3, f64, Option<usize>),
) -> Phase {
    let blocked = blocker(ship, wells).is_some();
    if ship.warp != Warp::Off {
        let active = way.and_then(|(frame, at)| (frame == ship.frame).then_some(at));
        helm.controls = Controls::default();
        ship.spin = DVec3::ZERO;
        let drop = align::missed(ship, active, (to, lock), align::drift(wells, ship.pos));
        *way = way.filter(|(frame, _)| *frame == ship.frame && !drop);
        helm.warp |= drop;
        return next(ship, blocked, false).0;
    }
    let (next_way, course) = plot(wells, ship, to, skip);
    *way = next_way.map(|at| (ship.frame, at));
    let ready = align::settled(ship, course);
    if ready {
        align::snap(ship, course);
    }
    let (phase, switch) = next(ship, blocked, ready);
    if phase != Phase::Waiting {
        helm.controls = Controls {
            turn: aim(ship.rot, course),
            ..Controls::default()
        };
        helm.warp |= switch;
        (ship.throttle, ship.assist) = (0.0, true);
    }
    phase
}

/// Flies the route: stops a drive still running on another course and waits for the drop-out,
/// then steers onto the course, asks for the warp drive and ends the route on arrival.
pub fn fly(
    (cosmos, time): (Cosmos, Res<Time>),
    mut autopilot: ResMut<Autopilot>,
    mut skies: ResMut<Skies>,
    mut helm: ResMut<Helm>,
    mut ship: Single<&mut Ship>,
) {
    let (universe, dt, time) = (&cosmos.universe, time.delta_secs(), cosmos.clock.seconds);
    (skies.beacon, skies.arrive) = (None, None);
    let held = autopilot.tier;
    let Some(target) = autopilot.target else {
        return recover(&mut autopilot, (&ship, &helm), dt);
    };
    if climbing(&mut autopilot, &ship, &skies, target) {
        autopilot.way = None;
        return climb(&mut autopilot, &mut ship, &mut helm, &skies, target);
    }
    let goal = autopilot
        .goal
        .get_or_insert_with(|| goal::resolve(universe, target));
    let lock = goal.lock;
    let here = ship_position(universe, ship.frame, ship.pos, time);
    let Some((to, arrived)) = here.and_then(|here| goal.reached(universe, here, time)) else {
        return autopilot.cancel();
    };
    if arrived {
        return arrive(&mut autopilot, &mut helm, &ship);
    }
    let (tier, to) = course::plan(goal, universe, (here, time), &ship, (to, held));
    mark(&mut skies, goal, (tier, ship.pos, to));
    autopilot.tier = tier;
    steer(
        &mut autopilot,
        (&mut ship, &mut helm),
        &skies,
        (time, to, lock),
    );
}

/// Starts a route when the board computer hands over a destination. A passenger starts none:
/// the route is the pilot's.
pub fn on_engage(event: On<Engage>, mut autopilot: ResMut<Autopilot>, fleet: Option<Res<Fleet>>) {
    if piloting(fleet) {
        autopilot.engage(event.0);
    }
}

/// What the route state is read from besides the autopilot.
type Watch<'w, 's> = (
    Res<'w, Skies>,
    Res<'w, Destination>,
    Option<Res<'w, Location>>,
    Query<'w, 's, &'static Ship>,
);

/// Shows the map and the HUD how far along the route the ship is, and what keeps the drive
/// from a course that is set. A route that arrived reads as arrived until the course changes.
pub fn report(
    (cosmos, autopilot): (Cosmos, Res<Autopilot>),
    (skies, destination, location, ships): Watch,
    mut status: ResMut<RouteStatus>,
    mut arrived: Local<Option<Target>>,
) {
    let Some(ship) = ships.iter().next() else {
        return;
    };
    if autopilot.phase != Phase::Arrived {
        *arrived = autopilot.target;
    }
    let other = destination.0.is_some_and(|wanted| Some(wanted) != *arrived);
    let left = autopilot.phase == Phase::Arrived && (other || destination.0.is_none());
    let phase = [autopilot.phase, Phase::Idle][usize::from(left)];
    let (universe, time) = (&cosmos.universe, cosmos.clock.seconds);
    let here = ship_position(universe, ship.frame, ship.pos, time);
    let to = autopilot.goal.as_ref().zip(here);
    let to = to.and_then(|(goal, here)| goal.reached(universe, here, time));
    let reading = block::Reading {
        phase,
        block: blocker(ship, &skies.wells).or(autopilot.lost.then_some(Block::Lost)),
        aligned: to.map_or(0, |(to, _)| aligned(ship.forward(), to)),
        course: destination.0.is_some(),
        seated: location.is_none_or(|at| at.travel == Travel::InShip),
    };
    status.set_if_neq(block::status(reading));
}
