//! Naming the body a route flies to, once the ship is near enough to arrive soon. The world reads the name
//! and builds the ground of that body before the drop-out. The name is held until the route ends, so the
//! world is told once, not every frame.

use bevy::prelude::*;

use super::align::lead;
use crate::computer::{Destination, RouteStatus, Target, ship_position};
use crate::ship::body::Ship;
use crate::ship::pilot::Autopilot;
use crate::ship::sim::Cosmos;
use crate::ship::tune::PREFETCH_SECONDS;
use crate::universe::{BodyId, Universe};
use crate::world::prefetch::Prefetch;

/// Returns true while a route is flown: the drive spools, runs, or the ship turns or leaves a planet
/// on the way to the course.
fn engaged(status: RouteStatus) -> bool {
    matches!(
        status,
        RouteStatus::Aligning(_)
            | RouteStatus::Spooling
            | RouteStatus::InWarp
            | RouteStatus::Dropping
            | RouteStatus::Climbing
    )
}

/// Returns the body to name: `goal` while a route flies to it and `held` names it already, or once
/// `eta` seconds to it fall within [`PREFETCH_SECONDS`]. Nothing when no route flies to a body.
pub(super) fn hint(
    held: Option<BodyId>,
    flying: bool,
    goal: Option<BodyId>,
    eta: f64,
) -> Option<BodyId> {
    let body = goal.filter(|_| flying)?;
    (held == Some(body) || eta <= PREFETCH_SECONDS).then_some(body)
}

/// Returns the seconds the ship needs to reach the goal of its route at the warp it is at, the same
/// distance the route steers by, or infinity when the route has no goal or the ship has no place.
fn arrival(universe: &Universe, ship: &Ship, autopilot: &Autopilot, time: f64) -> f64 {
    let here = ship_position(universe, ship.frame, ship.pos, time);
    let Some(goal) = autopilot.goal.as_ref() else {
        return f64::INFINITY;
    };
    let reach = here.and_then(|here| goal.reached(universe, here, time));
    reach.map_or(f64::INFINITY, |(to, _)| {
        lead(ship.warp, to.length(), goal.lock, autopilot.tier.cap())
    })
}

/// Writes the body the route flies to into [`Prefetch`]. Runs after the route status is reported, so the
/// status it reads is the one of this frame.
pub fn write(
    (destination, status, autopilot): (Res<Destination>, Res<RouteStatus>, Res<Autopilot>),
    cosmos: Cosmos,
    mut prefetch: ResMut<Prefetch>,
    ship: Single<&Ship>,
) {
    let goal = match destination.0 {
        Some(Target::Body(body)) => Some(body),
        _ => None,
    };
    let eta = arrival(&cosmos.universe, &ship, &autopilot, cosmos.clock.seconds);
    let next = hint(prefetch.0, engaged(*status), goal, eta);
    prefetch.set_if_neq(Prefetch(next));
}
