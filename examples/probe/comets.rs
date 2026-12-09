//! Stages that judge the first comet of the home system, the interface hidden: its nucleus and its
//! tails from 20 and from 2,000 nucleus radii, on the sunward side and on the side away from the
//! star. The universe clock is held at the comet's next perihelion, so its coma and tails are awake.
//!
//! Selected with `PROBE_STAGES=comets`. What to look for: a mottled dark nucleus; three jets on the
//! sunlit side; the ion tail exactly away from the star, straight and long; the dust tail curved
//! back along the orbit. From the sunward side the tails point away from the camera; from the far
//! side the ion tail points at it.

use std::f64::consts::TAU;

use abstractions::screens::HideHud;
use abstractions::universe::Comet;

use super::belts::hold;
use super::farshots::aim;
use super::*;

/// Frames a view is held before its shot: time for the coma and the tails to draw.
const SETTLE: u32 = 300;

/// Radians the camera turns off the line between the comet and the star, so the tails read as
/// tails and not as a point.
const OFF_AXIS: f64 = 0.4;

/// Returns the first comet of the home system, or nothing when it has none.
fn first_comet(world: &World) -> Option<Comet> {
    let universe = world.resource::<Universe>();
    universe.comets(universe.home().star).first().copied()
}

/// Returns the next time at or after `now` at which `comet` is at perihelion, when its mean anomaly
/// is a whole turn.
fn perihelion(comet: &Comet, now: f64) -> f64 {
    let mean = comet.orbit.anomaly + comet.orbit.motion * now;
    now + (-mean).rem_euclid(TAU) / comet.orbit.motion
}

/// Freezes the clock at the perihelion of the first comet, then puts the ship `radii` nucleus radii
/// from it, on its sunward side or on the side away from the star. Returns false when the home
/// system has no comet.
fn place_comet(
    world: &mut World,
    notes: &mut Notes,
    (radii, sunward, name): (f64, bool, &str),
) -> bool {
    world.resource_mut::<HideHud>().0 = true;
    let now = world.resource::<abstractions::space::Clock>().seconds;
    let Some(comet) = first_comet(world) else {
        return false;
    };
    let time = perihelion(&comet, now);
    let centre = comet.orbit.position(time);
    let to_star = -centre.normalize();
    let side = to_star.cross(DVec3::Y).normalize_or(DVec3::X);
    let sign = if sunward { 1.0 } else { -1.0 };
    let dir = sign * (to_star * OFF_AXIS.cos() + side * OFF_AXIS.sin());
    let from = centre + dir * radii * comet.radius;
    notes.frozen = Some(time);
    aim(world, from, centre);
    eprintln!(
        "PROBE comets {name}: {radii} radii of {:.0} m, perihelion in {:.0} s",
        comet.radius,
        time - now
    );
    true
}

/// Holds the ship at the view `(radii, sunward, name)` on the first comet and shoots it after
/// [`SETTLE`] frames.
fn comet_view(world: &mut World, notes: &mut Notes, frame: u32, view: (f64, bool, &str)) -> Act {
    let Some(t) = card_ready(world, notes, frame, true) else {
        return card_wait(frame);
    };
    if t == 1 && !place_comet(world, notes, view) {
        notes.frozen = None;
        return Act::Fail("the home system has no comet".into());
    }
    hold(world, notes);
    match t {
        SETTLE => {
            hygiene(world, view.2);
            notes.frozen = None;
            Act::Shoot(view.2.into())
        }
        _ => Act::Wait,
    }
}

/// The first comet from 20 nucleus radii, on its sunward side.
pub fn comet_near_sun(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    comet_view(world, notes, frame, (20.0, true, "K1-comet-near-sun"))
}

/// The first comet from 20 nucleus radii, on the side away from the star.
pub fn comet_near_anti(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    comet_view(world, notes, frame, (20.0, false, "K2-comet-near-anti"))
}

/// The first comet from 2,000 nucleus radii, on its sunward side.
pub fn comet_far_sun(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    comet_view(world, notes, frame, (2000.0, true, "K3-comet-far-sun"))
}

/// The first comet from 2,000 nucleus radii, on the side away from the star.
pub fn comet_far_anti(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    comet_view(world, notes, frame, (2000.0, false, "K4-comet-far-anti"))
}
