//! Finds where the belt stages stand: the mid orbit of the main belt of the home system and the
//! rock nearest to it, at one instant of the universe clock.

use abstractions::universe::belts::Family;
use abstractions::universe::{Asteroid, Belt, Probe, Sweep};

use super::*;

/// Metres of reach of the rock query around the point the camera is aimed from.
const REACH: f64 = 2.0e8;

/// The least distance in metres the belt camera keeps from its rock.
const STANDOFF: f64 = 3.0e3;

/// Returns the belt of the home system and a point on the mid orbit of its main swarm, in metres
/// from the star. A system with no giant has no main swarm, only a cold belt, and its first swarm
/// serves, or nothing when it has no swarm at all.
pub fn mid_belt(world: &World) -> Option<(Belt, DVec3)> {
    let universe = world.resource::<Universe>();
    let belt = universe.belt(universe.home().star);
    let swarm = belt
        .swarms
        .iter()
        .find(|s| s.family == Family::Main)
        .or(belt.swarms.first())?;
    let axis = 0.5 * (swarm.inner + swarm.outer);
    Some((belt, DVec3::X * axis))
}

/// Returns the rock of `belt` nearest to `at` at `time`, among the rocks within [`REACH`] of it.
pub fn nearest(belt: &Belt, at: DVec3, time: f64) -> Option<Asteroid> {
    let mut sweep = Sweep::default();
    belt.near(&Probe::new(at, REACH, time), 0.0, &mut sweep);
    let gap = |rock: &Asteroid| rock.orbit.position(time).distance_squared(at);
    sweep
        .found
        .into_iter()
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// Returns where the camera stands near `rock` at `time`: above it, out of the plane of the belt,
/// and far enough to see its whole shape. That is 3 km, or twice its diameter when more.
pub fn stand_off(rock: &Asteroid, time: f64) -> DVec3 {
    let distance = STANDOFF.max(2.0 * rock.diameter);
    rock.orbit.position(time) + DVec3::Y * distance
}
