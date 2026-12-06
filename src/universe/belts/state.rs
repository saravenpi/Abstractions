//! The Kepler orbit through a place and a velocity: the elements of a state vector.

use std::f64::consts::TAU;

use bevy::math::DVec3;

use super::super::kepler::{self, Kepler};

/// Returns the orbit around a body of gravitational parameter `mu` of a rock at `at` metres with
/// velocity `velocity` metres per second, both in the system frame, at `time` seconds. The state
/// must be bound: slower than the escape speed.
///
/// The usual formulas work in the astronomical frame, whose X is the system's +X, its Y the
/// system's -Z and its north the system's +Y. A near circle takes its periapsis at the node,
/// and a flat orbit its node on +X.
pub fn orbit(mu: f64, at: DVec3, velocity: DVec3, time: f64) -> Kepler {
    let sky = |v: DVec3| DVec3::new(v.x, -v.z, v.y);
    let (r, v) = (sky(at), sky(velocity));
    let spin = r.cross(v);
    let up = spin.normalize();
    let toward = (v.length_squared() - mu / r.length()) * r - r.dot(v) * v;
    let pointer = toward / mu;
    let e = pointer.length();
    let line = DVec3::new(-spin.y, spin.x, 0.0);
    let node = line.try_normalize().unwrap_or(DVec3::X);
    let angle = |from: DVec3, to: DVec3| up.dot(from.cross(to)).atan2(from.dot(to));
    let peri = match e > 1e-12 {
        true => pointer / e,
        false => node,
    };
    let nu = angle(peri, r);
    let big = ((1.0 - e * e).sqrt() * nu.sin()).atan2(e + nu.cos());
    let axis = 1.0 / (2.0 / r.length() - v.length_squared() / mu);
    let motion = kepler::motion(mu, axis);
    Kepler {
        axis,
        eccentricity: e,
        inclination: (spin.z / spin.length()).clamp(-1.0, 1.0).acos(),
        node: line.y.atan2(line.x).rem_euclid(TAU),
        periapsis: angle(node, peri).rem_euclid(TAU),
        anomaly: (big - e * big.sin() - motion * time).rem_euclid(TAU),
        motion,
    }
}
