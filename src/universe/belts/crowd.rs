//! How many rocks under 1 km a belt holds per cubic metre at a place and time, and how fast they
//! move about the flow of the belt there: what the small rocks are drawn from, see
//! [`super::small`].
//!
//! Each swarm's even semi-major axes are blurred by its eccentricities, and its plane by its
//! inclinations. In space the Kirkwood gaps fill in, since eccentric orbits cross them: in the
//! Sun's belt they show only in semi-major axis, not in where the rocks are.

use std::f64::consts::{PI, TAU};

use bevy::math::DVec3;

use super::super::hash::Rng;
use super::super::kepler;
use super::Belt;
use super::swarm::Swarm;
use super::tune::{CLASSES, CUT, NEAR_CELL, SLOPE, SMALLEST};

/// Most swarms a belt has: they fit 3 bits of a key.
pub const MOST_SWARMS: usize = 8;

/// Returns the rocks of `swarm` from [`SMALLEST`] to the smallest class of the lattice, from its
/// rocks over 1 km and the size distribution.
fn small_rocks(swarm: &Swarm) -> f64 {
    let above = |d: f64| (d / 1.0e3).powf(-SLOPE);
    swarm.rocks * (above(SMALLEST) - above(CLASSES[0]))
}

/// Returns the share of the rocks of `swarm` per metre of distance from the star at `r` metres:
/// its even semi-major axes blurred by a logistic as wide as its Rayleigh eccentricity scale
/// times the distance, `sqrt(3) / pi` of it.
fn radial(swarm: &Swarm, r: f64) -> f64 {
    let s = swarm.scales.0 * r * 3f64.sqrt() / PI;
    let rise = |x: f64| 1.0 / (1.0 + (-x / s).exp());
    let wide = swarm.outer - swarm.inner;
    if wide < s {
        let mid = rise(r - 0.5 * (swarm.inner + swarm.outer));
        return mid * (1.0 - mid) / s;
    }
    (rise(r - swarm.inner) - rise(r - swarm.outer)) / wide
}

/// Returns the rocks of `swarm` from 10 m to 1 km per cubic metre at `at` metres from a star of
/// gravitational parameter `mu`, at `time` seconds: its rocks times their share per metre of
/// distance, per radian of latitude (a Gaussian of its inclination scale) and per radian of
/// longitude, over `r^2 cos(latitude)`.
pub fn density(swarm: &Swarm, mu: f64, at: DVec3, time: f64) -> f64 {
    let r = at.length();
    let beta = (at.y / r).clamp(-1.0, 1.0).asin();
    let tilt = swarm.scales.1;
    let height = (-0.5 * (beta / tilt).powi(2)).exp() / (tilt * TAU.sqrt());
    let longitude = (-at.z).atan2(at.x) - kepler::motion(mu, r) * time;
    let share = radial(swarm, r) * height * swarm.along(longitude);
    small_rocks(swarm) * share / (r * r * beta.cos().max(1e-6))
}

/// Fills `weights` with the rocks each swarm of `belt` holds on average in a cube of side
/// [`NEAR_CELL`] centred on `at` at `time` seconds, and returns their sum.
pub fn cube(belt: &Belt, at: DVec3, time: f64, weights: &mut [f64; MOST_SWARMS]) -> f64 {
    let volume = NEAR_CELL.powi(3);
    for (swarm, weight) in belt.swarms.iter().zip(weights.iter_mut()) {
        *weight = density(swarm, belt.mu, at, time) * volume;
    }
    weights.iter().sum()
}

/// Returns the most a small rock moves, in metres per second, against the circular flow `r`
/// metres from the star of `belt`: [`CUT`] scales of its random velocity, the largest of every
/// swarm.
pub fn speed_bound(belt: &Belt, r: f64) -> f64 {
    let jolt = |s: &Swarm| (1.25 * s.scales.0 * s.scales.0 + s.scales.1 * s.scales.1).sqrt();
    let most = belt.swarms.iter().map(jolt).fold(0.0, f64::max);
    CUT * most * (belt.mu / r).sqrt()
}

/// Returns a Gaussian draw of scale 1 held within [`CUT`] scales, by the Box-Muller transform.
pub fn gauss(rng: &mut Rng) -> f64 {
    let radius = (-2.0 * rng.unit().max(f64::MIN_POSITIVE).ln()).sqrt();
    (radius * (TAU * rng.unit()).cos()).clamp(-CUT, CUT)
}
