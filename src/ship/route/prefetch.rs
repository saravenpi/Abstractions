//! Naming the body a route flies to, once the ship is near enough to arrive soon. The world reads the name
//! and builds the ground of that body before the drop-out. The name is held until the route ends, so the
//! world is told once, not every frame.

use bevy::prelude::*;

use super::align::lead;
use crate::computer::{Destination, RouteStatus, Target};
use crate::ship::body::Ship;
use crate::ship::pilot::Autopilot;
use crate::ship::sky::Skies;
use crate::ship::tune::PREFETCH_SECONDS;
use crate::space::Frame;
use crate::universe::BodyId;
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

/// Returns the seconds the ship needs to arrive at `body` in the system it is in, or infinity when it
/// is not in that system's space: a ship on a surface has its bodies in another frame.
fn arrival_in(skies: &Skies, ship: &Ship, autopilot: &Autopilot, body: BodyId) -> f64 {
    let index = skies
        .spec()
        .and_then(|system| system.planets.iter().position(|planet| planet.id == body));
    let well = index.and_then(|index| skies.wells.get(index + 1));
    match (well, &ship.frame) {
        (Some(well), Frame::System(_)) => {
            let distance = well.pos.distance(ship.pos);
            lead(ship.warp, distance, well.lock, autopilot.tier.cap())
        }
        _ => f64::INFINITY,
    }
}

/// Writes the body the route flies to into [`Prefetch`]. Runs after the route status is reported, so the
/// status it reads is the one of this frame.
pub fn write(
    (destination, status, autopilot): (Res<Destination>, Res<RouteStatus>, Res<Autopilot>),
    skies: Res<Skies>,
    mut prefetch: ResMut<Prefetch>,
    ship: Single<&Ship>,
) {
    let goal = match destination.0 {
        Some(Target::Body(body)) => Some(body),
        _ => None,
    };
    let eta = goal.map_or(f64::INFINITY, |body| {
        arrival_in(&skies, &ship, &autopilot, body)
    });
    let next = hint(prefetch.0, engaged(*status), goal, eta);
    prefetch.set_if_neq(Prefetch(next));
}
