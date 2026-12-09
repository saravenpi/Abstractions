//! The belts and comets of the system chart as [`Lane`]s: what the pointer picks on the
//! diagram and what the detail panel says about. A belt is a band of rocks around the star, a
//! comet a point on its orbit, placed where the chart draws it.

use bevy::prelude::*;

use super::small::radial;
use super::system::STAR_ROOM;
use crate::computer::{Board, Tab, Target, flat};
use crate::universe::belts::{Family, Swarm};
use crate::universe::{Belt, Comet, SystemSpec, Universe, comets as comet_orbits};

/// Smallest radial thickness in chart units of a belt band, so a narrow belt stays legible.
const MIN_BAND: f32 = 0.025;

/// A belt or a comet of the system chart, which the pointer picks and the detail panel
/// describes.
#[derive(Debug, Clone)]
pub struct Lane {
    /// What the panel calls it.
    pub title: String,
    /// The swarm of rocks of a belt, or nothing for a comet.
    pub swarm: Option<Swarm>,
    /// Its nearest and its farthest distance from the star in metres.
    pub metres: (f64, f64),
    /// Where a comet is drawn in chart units. Nothing for a belt, which is around the star.
    pub at: Vec2,
    /// The radii from the star in chart units that a belt covers, with its band padded, or
    /// the radius of a comet twice.
    pub radii: (f32, f32),
    /// True for a comet that is awake.
    pub active: bool,
}

/// Returns the chart radii a belt from the radius `inner` to `outer` covers: padded to
/// [`MIN_BAND`] and kept between the star and the rim of the chart.
pub fn band_radii(inner: f32, outer: f32) -> (f32, f32) {
    let pad = 0.5 * (MIN_BAND - (outer - inner)).max(0.0);
    ((inner - pad).max(0.5 * STAR_ROOM), (outer + pad).min(0.95))
}

/// Returns the name the panel gives a swarm of rocks.
fn family_title(family: Family) -> &'static str {
    match family {
        Family::Main => "Main asteroid belt",
        Family::Trojans => "Trojan asteroids",
        Family::Hildas => "Hilda asteroids",
        Family::Cold => "Cold outer belt",
    }
}

/// Returns the lane of the swarm `swarm` of a system whose sorted planet orbits are `orbits`.
fn belt_lane(swarm: Swarm, orbits: &[f64]) -> Lane {
    let (r_in, r_out) = (radial(swarm.inner, orbits), radial(swarm.outer, orbits));
    Lane {
        title: family_title(swarm.family).to_string(),
        metres: (swarm.inner, swarm.outer),
        at: Vec2::ZERO,
        radii: band_radii(r_in, r_out),
        active: false,
        swarm: Some(swarm),
    }
}

/// Returns the lane of `comet` at `now` seconds, among the sorted planet orbits `orbits`.
fn comet_lane(comet: Comet, orbits: &[f64], now: f64) -> Lane {
    let flat_pos = flat(comet.orbit.position(now));
    let r = radial(f64::from(flat_pos.length()), orbits);
    let dir = flat_pos.try_normalize().unwrap_or(Vec2::X);
    Lane {
        title: format!("Comet {}", comet.index + 1),
        swarm: None,
        metres: (comet.orbit.closest(), comet.orbit.farthest()),
        at: dir * r,
        radii: (r, r),
        active: comet.activity(now) > 0.0,
    }
}

/// Returns the lanes of `system` at `now` seconds: its belts first, then its comets.
pub fn system_lanes(system: &SystemSpec, now: f64) -> Vec<Lane> {
    let mut orbits: Vec<f64> = system.planets.iter().map(|p| p.orbit_radius).collect();
    orbits.sort_by(f64::total_cmp);
    let belts = Belt::of(system).swarms.into_iter();
    let belts = belts.map(|swarm| belt_lane(swarm, &orbits));
    let comets = comet_orbits::of(system).into_iter();
    belts
        .chain(comets.map(|comet| comet_lane(comet, &orbits, now)))
        .collect()
}

/// Returns the lanes of the system chart `board` shows, at `now` seconds. There are none on
/// any other chart, or while the universe is not known.
pub fn chart_lanes(board: &Board, universe: Option<&Universe>, now: f64) -> Vec<Lane> {
    if board.tab != Tab::System {
        return Vec::new();
    }
    let Some(universe) = universe else {
        return Vec::new();
    };
    let star = board.lines.iter().find_map(|line| match line.target {
        Target::Star(id) => Some(id),
        _ => None,
    });
    star.map_or_else(Vec::new, |star| system_lanes(&universe.system(star), now))
}
