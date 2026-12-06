//! The fiber of a query: from a point and a reach, the spans of orbital elements a rock within
//! reach must have.
//!
//! A rock's distance from the star is `a (1 - e cos E)`, its latitude `asin(sin i sin u)` with
//! `u` the angle from its node, and its longitude `node + u + g` with `g` the small turn of the
//! tilted plane. Each of the three fixes one angle of the rock once the others are binned, so a
//! query visits only the cells along that fiber. Every span here is wide enough to hold every
//! rock that can be within reach: none is ever missed.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::DVec3;

use super::lattice::Lattice;
use super::span::{Span, band};

/// What a query asks, worked out once: where the point lies seen from the star.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probe {
    /// The point, in metres from the star in the system frame.
    pub at: DVec3,
    /// The reach in metres.
    pub range: f64,
    /// Universe time in seconds.
    pub time: f64,
    /// Distances from the star in metres a rock within reach lies at.
    pub radius: Span,
    /// Sines of the latitudes a rock within reach lies at.
    pub rise: Span,
    /// Longitude of the point in radians, from +X toward -Z.
    pub longitude: f64,
    /// Most a rock within reach differs from the point in longitude, in radians.
    pub reach: f64,
}

impl Probe {
    /// Returns the probe of the point `at` with the reach `range` metres at `time` seconds.
    pub fn new(at: DVec3, range: f64, time: f64) -> Self {
        let r = at.length().max(f64::MIN_POSITIVE);
        let angle = if range < r { (range / r).asin() } else { PI };
        let lat = (at.y / r).clamp(-1.0, 1.0).asin();
        let rise = Span {
            lo: (lat - angle).max(-FRAC_PI_2).sin(),
            hi: (lat + angle).min(FRAC_PI_2).sin(),
        };
        let reach = match lat.abs() + angle < FRAC_PI_2 {
            true => (angle.sin() / lat.cos()).min(1.0).asin(),
            false => PI,
        };
        Self {
            at,
            range,
            time,
            radius: Span { lo: r, hi: r }.widen(range),
            rise,
            longitude: (-at.z).atan2(at.x),
            reach,
        }
    }
}

/// One branch of the angle from the node, for one inclination bin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lift {
    /// The inclination bin.
    pub tilt: u32,
    /// Longitudes of the ascending node in radians a rock within reach has on this branch.
    pub node: Span,
    /// Most turn in longitude its tilted plane gives, in radians: `asin(tan^2(i / 2))`.
    pub reduction: f64,
}

/// Fills `out` with the branches of every inclination bin of `lattice` that can reach the
/// latitudes of `probe`: two per bin, the rising and the falling side of the orbit.
pub fn lifts(probe: &Probe, lattice: &Lattice, out: &mut Vec<Lift>) {
    out.clear();
    for tilt in 0..lattice.tilts.0 {
        let span = lattice.tilt(tilt);
        let sines = Span {
            lo: span.lo.sin(),
            hi: span.hi.min(FRAC_PI_2).sin(),
        };
        let Some(x) = band(sines, probe.rise) else {
            continue;
        };
        let reduction = (0.5 * span.hi).tan().powi(2).min(1.0).asin();
        let (lo, hi) = (x.lo.asin(), x.hi.asin());
        let widen = probe.reach + reduction;
        for (lo, hi) in [(lo, hi), (PI - hi, PI - lo)] {
            let node = Span { lo: -hi, hi: -lo }
                .shift(probe.longitude)
                .widen(widen);
            out.push(Lift {
                tilt,
                node,
                reduction,
            });
        }
    }
}

/// One branch of the eccentric anomaly, for one ring and one eccentricity bin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    /// The eccentricity bin.
    pub ecc: u32,
    /// Mean anomalies in radians a rock within reach has now.
    pub mean: Span,
    /// Its true anomaly less its mean anomaly, in radians: the equation of the centre.
    pub centre: Span,
    /// How far its mean longitude moved since time 0, in radians: the ring's mean motions times
    /// the time.
    pub drift: Span,
}

/// Returns the true anomaly in radians at eccentric anomaly `big` for eccentricity `e`, on the
/// same turn as `big`.
fn true_anomaly(big: f64, e: f64) -> f64 {
    let beta = e / (1.0 + (1.0 - e * e).sqrt());
    big + 2.0 * (beta * big.sin()).atan2(1.0 - beta * big.cos())
}

/// Returns the most the true anomaly differs from the mean anomaly at eccentricity `e`: the
/// largest gap between the eccentric and the mean anomaly, `e`, plus the largest between the
/// true and the eccentric, `2 (atan sqrt k - atan (1 / sqrt k))` with `k = sqrt((1 + e) / (1 - e))`.
fn centre_bound(e: f64) -> f64 {
    let k = ((1.0 + e) / (1.0 - e)).sqrt().sqrt();
    e + 2.0 * (k.atan() - k.recip().atan())
}

/// Returns the branch of eccentric anomalies `big` for eccentricities `ecc` (bin `bin`) with
/// mean longitudes drifting by `drift`.
fn arc(big: Span, (bin, ecc): (u32, Span), drift: Span) -> Arc {
    let mean_at = |b: f64, e: f64| b - e * b.sin();
    let mean = Span {
        lo: mean_at(big.lo, ecc.lo).min(mean_at(big.lo, ecc.hi)),
        hi: mean_at(big.hi, ecc.lo).max(mean_at(big.hi, ecc.hi)),
    };
    let truth = Span {
        lo: true_anomaly(big.lo, ecc.lo).min(true_anomaly(big.lo, ecc.hi)),
        hi: true_anomaly(big.hi, ecc.lo).max(true_anomaly(big.hi, ecc.hi)),
    };
    let bound = centre_bound(ecc.hi);
    let most = Span { lo: 0.0, hi: 0.0 }.widen(bound);
    Arc {
        ecc: bin,
        mean,
        centre: truth.minus(mean).meet(most).unwrap_or(most),
        drift,
    }
}

/// Returns the branches of ring `ring` and eccentricity bin `ecc` of `lattice` that reach the
/// distances of `probe`, around a star of gravitational parameter `mu`: the two sides of the
/// orbit, before and after the apoapsis, or nothing when no rock of the bin comes that near.
pub fn arcs(
    probe: &Probe,
    lattice: &Lattice,
    mu: f64,
    (ring, ecc): (u32, u32),
) -> Option<[Arc; 2]> {
    let axis = lattice.ring(ring);
    let target = Span {
        lo: 1.0 - probe.radius.hi / axis.lo,
        hi: 1.0 - probe.radius.lo / axis.hi,
    };
    let span = lattice.ecc(ecc);
    let x = band(span, target)?;
    let motion = |a: f64| (mu / (a * a * a)).sqrt() * probe.time;
    let drift = Span {
        lo: motion(axis.hi),
        hi: motion(axis.lo),
    };
    let (near, far) = (x.hi.clamp(-1.0, 1.0).acos(), x.lo.clamp(-1.0, 1.0).acos());
    let up = Span { lo: near, hi: far };
    let down = Span {
        lo: TAU - far,
        hi: TAU - near,
    };
    Some([up, down].map(|big| arc(big, (ecc, span), drift)))
}
