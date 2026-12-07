//! Swarms: the groups of rocks of one belt that share a shape, each reached by its own cells.

use std::f64::consts::{PI, TAU};

use super::lattice::Lattice;
use super::span::Span;
use super::tune::{CUT, HILDA_LIBRATION, LIBRATION};

/// What shaped a swarm of rocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// A main belt inside a giant planet, stirred by it and cut by its resonances.
    Main,
    /// The Trojans: rocks on the giant's own orbit, 60 degrees ahead of and behind it.
    Trojans,
    /// The Hildas: rocks in the giant's 3:2 resonance, turning three times while it turns twice.
    Hildas,
    /// A belt no giant stirred: cold, flat and without gaps, from the snow line out.
    Cold,
}

/// One group of rocks of a belt, all on orbits drawn the same way.
#[derive(Debug, Clone, PartialEq)]
pub struct Swarm {
    /// What shaped it.
    pub family: Family,
    /// Smallest semi-major axis of its rocks in metres.
    pub inner: f64,
    /// Largest semi-major axis of its rocks in metres, equal to `inner` for the Trojans and the
    /// Hildas.
    pub outer: f64,
    /// Rayleigh scales of the eccentricity and of the inclination in radians.
    pub scales: (f64, f64),
    /// Rocks wider than 1 km, on average.
    pub rocks: f64,
    /// Mean longitude in radians at time 0 of the giant the Trojans and the Hildas follow, 0 for
    /// other swarms.
    pub lead: f64,
    /// Spans of semi-major axis in metres that resonances and planets emptied.
    pub gaps: Vec<Span>,
    /// The orbital cells of each size class.
    pub(super) lattices: Vec<Lattice>,
}

impl Swarm {
    /// Returns the largest eccentricity and inclination in radians of its rocks.
    pub fn most(&self) -> (f64, f64) {
        (CUT * self.scales.0, CUT * self.scales.1)
    }

    /// Returns true when the semi-major axis `axis` in metres lies in a gap.
    pub fn cleared(&self, axis: f64) -> bool {
        self.gaps.iter().any(|gap| gap.lo <= axis && axis <= gap.hi)
    }

    /// Returns the share of its rocks whose semi-major axis lies in `axis`, in metres: even from
    /// `inner` to `outer`. Gaps are left out later, rock by rock, see [`Swarm::cleared`].
    pub fn share(&self, axis: Span) -> f64 {
        if self.outer <= self.inner {
            return 1.0;
        }
        (axis.hi.min(self.outer) - axis.lo.max(self.inner)).max(0.0) / (self.outer - self.inner)
    }

    /// Returns the share of its rocks per radian of mean longitude at `longitude` radians at time
    /// 0: even for most swarms, two bumps 60 degrees either side of the giant for the Trojans.
    pub fn along(&self, longitude: f64) -> f64 {
        if self.family != Family::Trojans {
            return 1.0 / TAU;
        }
        let bump = |centre: f64| (-0.5 * (wrap(longitude - centre) / LIBRATION).powi(2)).exp();
        let sum = bump(self.lead + PI / 3.0) + bump(self.lead - PI / 3.0);
        sum / (2.0 * LIBRATION * TAU.sqrt())
    }

    /// Returns the share of its rocks per square radian at mean longitude `longitude` and
    /// longitude of the periapsis `peri`, at time 0. The Hildas keep the resonant angle
    /// `3 lead - 2 longitude - peri` near 0, so their periapsis follows their longitude; other
    /// swarms have even periapses.
    pub fn crowd(&self, longitude: f64, peri: f64) -> f64 {
        if self.family != Family::Hildas {
            return self.along(longitude) / TAU;
        }
        let angle = wrap(3.0 * self.lead - 2.0 * longitude - peri);
        let spread = (-0.5 * (angle / HILDA_LIBRATION).powi(2)).exp();
        spread / (HILDA_LIBRATION * TAU.sqrt() * TAU)
    }
}

/// Returns the angle `angle` in radians brought into `[-pi, pi)`.
fn wrap(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Returns the share of a Rayleigh draw of scale `scale`, cut at [`CUT`] scales, that falls in
/// `span`.
pub fn rayleigh_share(scale: f64, span: Span) -> f64 {
    let tail = |x: f64| (-0.5 * (x / scale).powi(2)).exp();
    (tail(span.lo) - tail(span.hi)) / (1.0 - tail(CUT * scale))
}

/// Returns a Rayleigh draw of scale `scale` held inside `span`, from a uniform number `unit` from
/// 0 to 1, by inverting the cumulative share.
pub fn rayleigh_draw(scale: f64, span: Span, unit: f64) -> f64 {
    let tail = |x: f64| (-0.5 * (x / scale).powi(2)).exp();
    let (lo, hi) = (tail(span.lo), tail(span.hi));
    let left = (lo - unit * (lo - hi)).max(f64::MIN_POSITIVE);
    (-2.0 * scale * scale * left.ln())
        .sqrt()
        .clamp(span.lo, span.hi)
}
