//! Kepler orbits: an ellipse around a star, and where a body on it is at any time.
//!
//! Planets keep circular orbits in the XZ plane, see [`super::Orbit`]. Small bodies, asteroids and
//! comets, need the whole ellipse: an eccentricity and a tilt.

use std::f64::consts::TAU;

use bevy::math::DVec3;

/// Newton steps at most when solving Kepler's equation. Started at `pi` the method converges for
/// every eccentricity under 1 (Charles and Tatum 1998, "The convergence of Newton-Raphson
/// iteration with Kepler's equation", Celestial Mechanics 69, 357), in under 10 steps for a
/// comet and 4 for an asteroid.
const STEPS: usize = 40;

/// Change of the eccentric anomaly in radians under which a Newton step stops.
const SETTLED: f64 = 1e-13;

/// An elliptic orbit around a star, in the system frame: the reference plane is XZ, +Y is its
/// north, and an orbit of inclination 0 turns the way the planets do, from +X toward -Z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kepler {
    /// Semi-major axis in metres.
    pub axis: f64,
    /// Eccentricity, from 0 for a circle to under 1.
    pub eccentricity: f64,
    /// Inclination to the XZ plane in radians, from 0 to `pi`.
    pub inclination: f64,
    /// Longitude of the ascending node in radians, from +X toward -Z.
    pub node: f64,
    /// Argument of the periapsis in radians, from the ascending node along the motion.
    pub periapsis: f64,
    /// Mean anomaly at time 0 in radians.
    pub anomaly: f64,
    /// Mean motion in radians per second.
    pub motion: f64,
}

/// Returns the mean motion in radians per second of an orbit of semi-major axis `axis` metres
/// around a body of gravitational parameter `mu`: `sqrt(mu / a^3)`.
pub fn motion(mu: f64, axis: f64) -> f64 {
    (mu / (axis * axis * axis)).sqrt()
}

/// Returns the eccentric anomaly in radians that solves Kepler's equation `E - e sin E = M` for
/// the mean anomaly `mean` and the eccentricity `e`, under 1, by Newton's method. The result
/// lies within a step of `[0, 2 pi)`.
pub fn solve(mean: f64, e: f64) -> f64 {
    let m = mean.rem_euclid(TAU);
    let mut big = if e < 0.8 {
        m + e * m.sin()
    } else {
        std::f64::consts::PI
    };
    for _ in 0..STEPS {
        let step = (big - e * big.sin() - m) / (1.0 - e * big.cos());
        big -= step;
        if step.abs() < SETTLED {
            break;
        }
    }
    big
}

impl Kepler {
    /// Returns the seconds of one turn.
    pub fn period(&self) -> f64 {
        TAU / self.motion
    }

    /// Returns the unit vectors in the system frame toward the periapsis, and a quarter turn
    /// ahead of it along the motion.
    ///
    /// The usual astronomical frame has its X toward +X, its Y toward -Z and its Z, the north,
    /// toward +Y.
    pub fn axes(&self) -> (DVec3, DVec3) {
        let (so, co) = self.node.sin_cos();
        let (sw, cw) = self.periapsis.sin_cos();
        let (si, ci) = self.inclination.sin_cos();
        let frame = |x: f64, y: f64, z: f64| DVec3::new(x, z, -y);
        let toward = frame(co * cw - so * sw * ci, so * cw + co * sw * ci, sw * si);
        let ahead = frame(-co * sw - so * cw * ci, -so * sw + co * cw * ci, cw * si);
        (toward, ahead)
    }

    /// Returns the position in metres from the star and the velocity in metres per second at
    /// `time` seconds.
    pub fn state(&self, time: f64) -> (DVec3, DVec3) {
        let e = self.eccentricity;
        let big = solve(self.anomaly + self.motion * time, e);
        let (s, c) = big.sin_cos();
        let root = (1.0 - e * e).sqrt();
        let (toward, ahead) = self.axes();
        let position = self.axis * ((c - e) * toward + root * s * ahead);
        let rate = self.axis * self.motion / (1.0 - e * c);
        (position, rate * (root * c * ahead - s * toward))
    }

    /// Returns the position in metres from the star at `time` seconds.
    pub fn position(&self, time: f64) -> DVec3 {
        self.state(time).0
    }

    /// Returns the distance in metres from the star at its closest, the periapsis.
    pub fn closest(&self) -> f64 {
        self.axis * (1.0 - self.eccentricity)
    }

    /// Returns the distance in metres from the star at its farthest, the apoapsis.
    pub fn farthest(&self) -> f64 {
        self.axis * (1.0 + self.eccentricity)
    }
}
