//! Small rock tests: state vectors give back their orbit, small rocks come back from their id,
//! a query misses none in its reach, and their sizes and gravity follow the physics.

use std::f64::consts::TAU;

use bevy::math::DVec3;

use super::super::GRAVITATION;
use super::super::kepler::{self, Kepler};
use super::crowd::density;
use super::rig::{main_rank, shaped};
use super::state::orbit;
use super::tune::{NEAR_EPOCH, NEAR_REACH, SMALLEST};
use super::{Asteroid, Belt, Probe, Sweep};

/// The Sun's gravitational parameter in cubic metres per second squared.
const SUN_MU: f64 = 1.327_124_4e20;

/// Universe time of the tests in seconds: near the end of an epoch, where the search for small
/// rocks reaches farthest back.
const LATE: f64 = 40.0 * NEAR_EPOCH + 0.99 * NEAR_EPOCH;

/// Returns the small rocks of `belt` within `reach` metres of a point in the middle of its main
/// belt at longitude `turn` radians, at time [`LATE`].
fn small(belt: &Belt, reach: f64, turn: f64) -> Vec<Asteroid> {
    let swarm = &belt.swarms[main_rank(belt)];
    let r = 0.5 * (swarm.inner + swarm.outer);
    let at = DVec3::new(turn.cos(), 0.0, -turn.sin()) * r;
    let mut sweep = Sweep::default();
    belt.near(&Probe::new(at, reach, LATE), 0.0, &mut sweep);
    sweep.found.into_iter().filter(|r| r.id.epoch > 0).collect()
}

/// An orbit read back from its place and velocity puts the body where the first one does, for a
/// tilted ellipse and for a flat circle.
#[test]
fn state_vectors_give_back_their_orbit() {
    let axis = 4.0e11;
    let tilted = Kepler {
        axis,
        eccentricity: 0.2,
        inclination: 0.3,
        node: 1.0,
        periapsis: 2.0,
        anomaly: 0.5,
        motion: kepler::motion(SUN_MU, axis),
    };
    let flat = Kepler {
        eccentricity: 0.0,
        inclination: 0.0,
        ..tilted
    };
    for first in [tilted, flat] {
        let (at, velocity) = first.state(1.0e6);
        let back = orbit(SUN_MU, at, velocity, 1.0e6);
        for time in [0.0, 3.0e7, 1.0e9] {
            let gap = back.position(time).distance(first.position(time));
            assert!(gap < 1.0e-6 * axis, "{first:?} {back:?} at {time}: {gap} m");
        }
    }
}

/// Small rocks lie within the reach asked, from 10 m to 1 km, and each comes back the same from
/// its id, at any time.
#[test]
fn small_rocks_come_back_from_their_id() {
    let belt = Belt::of(&shaped());
    let rocks: Vec<_> = (0..12)
        .flat_map(|k| small(&belt, NEAR_REACH, f64::from(k) * TAU / 12.0))
        .collect();
    println!("{} small rocks across 12 places", rocks.len());
    assert!(rocks.len() > 5);
    for rock in &rocks {
        assert!((SMALLEST..=1.0e3).contains(&rock.diameter), "{rock:?}");
        assert_eq!(belt.asteroid(rock.id), Some(*rock));
        assert!(rock.orbit.eccentricity < 1.0);
    }
}

/// A query finds every small rock in its reach: the rocks of a query twice as wide that lie in
/// the reach are the same rocks.
#[test]
fn a_small_query_misses_nothing() {
    let belt = Belt::of(&shaped());
    for turn in [0.0, 2.0, 4.0] {
        let mut near = small(&belt, 0.5 * NEAR_REACH, turn);
        let mut wide = small(&belt, NEAR_REACH, turn);
        let swarm = &belt.swarms[main_rank(&belt)];
        let r = 0.5 * (swarm.inner + swarm.outer);
        let at = DVec3::new(turn.cos(), 0.0, -turn.sin()) * r;
        wide.retain(|rock| rock.orbit.position(LATE).distance(at) <= 0.5 * NEAR_REACH);
        let key = |rock: &Asteroid| (rock.id.epoch, rock.id.key);
        near.sort_by_key(key);
        wide.sort_by_key(key);
        assert_eq!(near, wide, "at {turn} rad");
    }
}

/// Half the small rocks are wider than `10 m x 2^(1 / 2.5)`, 13.2 m, as `N(>D)` falls as
/// `D^-2.5`; each pulls as a ball of its density, micro-g for the smallest, and lets go of what
/// leaves faster than `sqrt(2 g R)`.
#[test]
fn small_rocks_follow_the_size_law_and_their_gravity() {
    let belt = Belt::of(&shaped());
    let rocks: Vec<_> = (0..24)
        .flat_map(|k| small(&belt, NEAR_REACH, f64::from(k) * TAU / 24.0))
        .collect();
    assert!(rocks.len() > 30, "{}", rocks.len());
    let wide = rocks.iter().filter(|r| r.diameter > 13.2).count() as f64;
    let share = wide / rocks.len() as f64;
    assert!((0.3..0.7).contains(&share), "{share} of {}", rocks.len());
    for rock in &rocks {
        let radius = 0.5 * rock.diameter;
        let ball = 4.0 / 3.0 * std::f64::consts::PI * GRAVITATION * rock.density() * radius;
        let g = rock.surface_gravity();
        assert!((g / ball - 1.0).abs() < 1e-9, "{rock:?}");
        assert!(g < 1.0e-3, "{rock:?}");
        assert!((rock.escape_speed() - (2.0 * g * radius).sqrt()).abs() < 1e-12);
    }
}

/// The middle of a main belt holds its small rocks spread over its ring: the density there times
/// the ring's volume, `2 pi r^2 (outer - inner) sqrt(2 pi) i`, gives back the rocks from 10 m to
/// 1 km, about 100,000 times those over 1 km. The Sun's belt holds 3e-24 per cubic metre.
#[test]
fn the_belt_is_as_empty_as_the_real_one() {
    let belt = Belt::of(&shaped());
    let swarm = &belt.swarms[main_rank(&belt)];
    let r = 0.5 * (swarm.inner + swarm.outer);
    let n = density(swarm, belt.mu, DVec3::X * r, 0.0);
    let ring = TAU * r * r * (swarm.outer - swarm.inner) * TAU.sqrt() * swarm.scales.1;
    let rocks = n * ring / (swarm.rocks * 1.0e5);
    println!("{n:.3e} small rocks per cubic metre, {rocks:.3} of the expected count");
    assert!((0.7..1.3).contains(&rocks), "{rocks}");
}
