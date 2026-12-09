//! Stages that judge the main belt of the home system, the interface hidden: the nearest rock from
//! a few kilometres, the belt along the way that rock moves, and the star seen from the same place.
//!
//! Selected with `PROBE_STAGES=belts`. Each stage boards the ship by itself and holds the universe
//! clock at one instant, so the rocks stand still. What to look for: the rock lit from the star,
//! with its pit shading and its form and its class colour; along the belt, rocks of many sizes in
//! a stream of points; the star as one bright point with no rock in front of it.

use abstractions::screens::HideHud;

use super::beltfind::{mid_belt, nearest, stand_off};
use super::farshots::aim;
use super::*;

/// Frames a view is held before its shot: time for the rocks near the camera to stream in.
const SETTLE: u32 = 300;

/// The view a belt stage shoots.
#[derive(Clone, Copy)]
pub enum Aim {
    /// The nearest rock.
    Rock,
    /// The way the nearest rock moves, along the belt.
    Along,
    /// The star.
    Star,
}

/// Pins the universe clock to the frozen instant of the stage, if it has one.
pub fn hold(world: &mut World, notes: &Notes) {
    if let Some(time) = notes.frozen {
        world.resource_mut::<abstractions::space::Clock>().seconds = time;
    }
}

/// Freezes the universe clock, then puts the ship near the nearest rock of the main belt, looking
/// as `aim_at` says. Returns false when the system has no main belt or no rock within reach.
fn place_belt(world: &mut World, notes: &mut Notes, aim_at: Aim) -> bool {
    world.resource_mut::<HideHud>().0 = true;
    let time = world.resource::<abstractions::space::Clock>().seconds;
    let Some((belt, mid)) = mid_belt(world) else {
        return false;
    };
    let Some(rock) = nearest(&belt, mid, time) else {
        return false;
    };
    let from = stand_off(&rock, time);
    let toward = match aim_at {
        Aim::Rock => rock.orbit.position(time),
        Aim::Along => from + rock.orbit.state(time).1,
        Aim::Star => DVec3::ZERO,
    };
    notes.frozen = Some(time);
    aim(world, from, toward);
    eprintln!(
        "PROBE belts: nearest rock {:.0} m across, camera {:.0} m from it",
        rock.diameter,
        from.distance(rock.orbit.position(time))
    );
    true
}

/// Holds the ship near the nearest rock of the main belt, looking as `aim_at` says, and shoots
/// `name` after [`SETTLE`] frames.
fn belt_view(world: &mut World, notes: &mut Notes, frame: u32, (aim_at, name): (Aim, &str)) -> Act {
    let Some(t) = card_ready(world, notes, frame, true) else {
        return card_wait(frame);
    };
    if t == 1 && !place_belt(world, notes, aim_at) {
        notes.frozen = None;
        return Act::Fail(format!(
            "{name}: the home system has no rock in the main belt"
        ));
    }
    hold(world, notes);
    match t {
        SETTLE => {
            hygiene(world, name);
            notes.frozen = None;
            Act::Shoot(name.into())
        }
        _ => Act::Wait,
    }
}

/// The nearest rock of the main belt from a few kilometres.
pub fn belt_rock(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    belt_view(world, notes, frame, (Aim::Rock, "B1-belt-rock"))
}

/// The main belt along the way the nearest rock moves.
pub fn belt_along(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    belt_view(world, notes, frame, (Aim::Along, "B2-belt-along"))
}

/// The star from the main belt.
pub fn belt_star(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    belt_view(world, notes, frame, (Aim::Star, "B3-belt-star"))
}
