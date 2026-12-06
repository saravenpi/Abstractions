//! Kepler orbit tests: the equation is solved, orbits close, speeds follow vis-viva, and a flat
//! circle turns the way the planets do.

use std::f64::consts::TAU;

use super::kepler::{Kepler, motion, solve};
use super::spec::Orbit;
use super::units::{AU, GRAVITATION, SUN_MASS};

/// Gravitational parameter of a star of one Sun.
const MU: f64 = GRAVITATION * SUN_MASS;

/// Returns an orbit of `axis` metres and eccentricity `e`, tilted by 0.4 radians.
fn tilted(axis: f64, e: f64) -> Kepler {
    Kepler {
        axis,
        eccentricity: e,
        inclination: 0.4,
        node: 1.1,
        periapsis: 2.3,
        anomaly: 0.7,
        motion: motion(MU, axis),
    }
}

/// The eccentric anomaly solves Kepler's equation to 1e-12 from circles to comets.
#[test]
fn kepler_equation_is_solved() {
    for e in [0.0, 0.1, 0.3, 0.7, 0.95, 0.995] {
        for step in 0..64 {
            let mean = f64::from(step) * 0.2 - 3.0;
            let big = solve(mean, e);
            let error = (big - e * big.sin() - mean).rem_euclid(TAU);
            assert!(
                error.min(TAU - error) < 1e-12,
                "e {e}, mean {mean}: {error}"
            );
        }
    }
}

/// After one period a body is back where it started, its distance stays between periapsis and
/// apoapsis, and its speed follows vis-viva, `v^2 = mu (2 / r - 1 / a)`.
#[test]
fn orbits_close_and_follow_vis_viva() {
    for e in [0.0, 0.2, 0.9] {
        let orbit = tilted(3.0 * AU, e);
        let start = orbit.position(1.0e5);
        let again = orbit.position(1.0e5 + orbit.period());
        assert!(start.distance(again) < 1.0e-6 * orbit.axis, "e {e}");
        for step in 0..50 {
            let (at, speed) = orbit.state(f64::from(step) * orbit.period() / 50.0);
            let r = at.length();
            assert!(orbit.closest() * (1.0 - 1e-9) <= r && r <= orbit.farthest() * (1.0 + 1e-9));
            let viva = MU * (2.0 / r - 1.0 / orbit.axis);
            assert!((speed.length_squared() / viva - 1.0).abs() < 1e-9, "e {e}");
        }
    }
}

/// A flat circular orbit is where a planet's circular orbit of the same radius and phase is.
#[test]
fn a_flat_circle_turns_like_the_planets() {
    let axis = 2.0 * AU;
    let flat = Kepler {
        inclination: 0.0,
        node: 0.0,
        periapsis: 0.0,
        eccentricity: 0.0,
        ..tilted(axis, 0.0)
    };
    let planet = Orbit {
        radius: axis,
        seconds: flat.period(),
        phase: 0.7,
    };
    for time in [0.0, 1.0e6, 3.0e7] {
        let gap = flat.position(time).distance(planet.at(time));
        assert!(gap < 1e-6 * axis, "{time}: {gap}");
    }
}
