//! Where a system's rocks lie: a main belt, Trojans and Hildas when a giant shaped them, a cold
//! belt when none did.

use super::super::record::PlanetClass;
use super::super::spec::{PlanetSpec, SystemSpec};
use super::lattice::{Lattice, Outline};
use super::span::Span;
use super::swarm::{Family, Swarm};
use super::tune::{
    CHAOS, CLASSES, COLD, COLD_SHARE, COLD_SPAN, EDGES, GAPS, HILDA, HILDA_RESONANCE, HILDA_SHARE,
    LARGEST, SLOPE, STIRRED, TROJAN, TROJAN_SHARE,
};

/// Returns the semi-major axis in metres where a rock turns `turns` times while the giant on
/// `axis` metres turns `giant` times: Kepler's third law, `a (giant / turns)^(2/3)`.
fn resonance(axis: f64, (turns, giant): (f64, f64)) -> f64 {
    axis * (giant / turns).powf(2.0 / 3.0)
}

/// Returns the band of semi-major axis in metres each planet of `system` clears around its
/// orbit, its chaotic zone, see [`CHAOS`].
fn cleared(system: &SystemSpec) -> Vec<Span> {
    let star = system.star.mu();
    let zone = |p: &PlanetSpec| {
        let half = CHAOS.0 * (p.mu() / star).powf(CHAOS.1) * p.orbit_radius;
        Span {
            lo: p.orbit_radius - half,
            hi: p.orbit_radius + half,
        }
    };
    system.planets.iter().map(zone).collect()
}

/// Returns the lattices of every size class of a swarm over `outline` with `rocks` rocks wider
/// than 1 km: each class holds the rocks the size distribution gives it.
fn lattices(outline: Outline, rocks: f64) -> Vec<Lattice> {
    let tops = CLASSES.iter().skip(1).copied().chain([LARGEST]);
    let above = |d: f64| rocks * (d / 1.0e3).powf(-SLOPE);
    let class = |(low, high): (&f64, f64)| {
        let span = Span { lo: *low, hi: high };
        Lattice::new(outline, span, above(span.lo) - above(span.hi))
    };
    CLASSES.iter().zip(tops).map(class).collect()
}

/// Returns a swarm of `family` from `inner` to `outer` metres with the Rayleigh `scales` and
/// `rocks` rocks wider than 1 km, with no gaps and no lead yet.
fn swarm(family: Family, (inner, outer): (f64, f64), scales: (f64, f64), rocks: f64) -> Swarm {
    let mut swarm = Swarm {
        family,
        inner,
        outer,
        scales,
        rocks,
        lead: 0.0,
        gaps: Vec::new(),
        lattices: Vec::new(),
    };
    let outline = Outline {
        inner,
        outer,
        most: swarm.most(),
    };
    swarm.lattices = lattices(outline, rocks);
    swarm
}

/// Returns the main belt inside `giant`: from its 4:1 to its 2:1 resonance, emptied at its
/// Kirkwood gaps and around every planet's orbit.
fn main(system: &SystemSpec, giant: &PlanetSpec, rocks: f64) -> Swarm {
    let a = giant.orbit_radius;
    let edges = (resonance(a, EDGES[0]), resonance(a, EDGES[1]));
    let mut belt = swarm(Family::Main, edges, STIRRED, rocks);
    let pull = (giant.mu() / system.star.mu()).sqrt();
    let gap = |&(turns, of, width): &(f64, f64, f64)| {
        let at = resonance(a, (turns, of));
        Span { lo: at, hi: at }.widen(width * pull * at)
    };
    belt.gaps = GAPS.iter().map(gap).chain(cleared(system)).collect();
    belt
}

/// Returns the swarm of `family` that follows `giant`: the Trojans on its own orbit, gathered 60
/// degrees ahead of and behind it, or the Hildas in its 3:2 resonance, their periapsis locked to
/// it.
fn follower(giant: &PlanetSpec, family: Family, rocks: f64) -> Swarm {
    let a = giant.orbit_radius;
    let (at, scales, share) = match family {
        Family::Hildas => (resonance(a, HILDA_RESONANCE), HILDA, HILDA_SHARE),
        _ => (a, TROJAN, TROJAN_SHARE),
    };
    let mut swarm = swarm(family, (at, at), scales, rocks * share);
    swarm.lead = giant.orbit_phase;
    swarm
}

/// Returns the cold belt of a system with no giant: from the snow line at `snow` metres out to
/// [`COLD_SPAN`] times it, emptied around every planet's orbit.
fn cold(system: &SystemSpec, snow: f64, rocks: f64) -> Swarm {
    let span = (snow, COLD_SPAN * snow);
    let mut belt = swarm(Family::Cold, span, COLD, rocks * COLD_SHARE);
    belt.gaps = cleared(system);
    belt
}

/// Returns the swarms of `system`, whose snow line lies at `snow` metres, with `rocks` rocks
/// wider than 1 km in its main belt: a main belt, Trojans and Hildas shaped by the innermost
/// giant, or a cold belt when the system has no giant.
pub(super) fn swarms(system: &SystemSpec, snow: f64, rocks: f64) -> Vec<Swarm> {
    let giant = system
        .planets
        .iter()
        .find(|p| p.record.class == PlanetClass::GasGiant);
    match giant {
        Some(giant) => vec![
            main(system, giant, rocks),
            follower(giant, Family::Trojans, rocks),
            follower(giant, Family::Hildas, rocks),
        ],
        None => vec![cold(system, snow, rocks)],
    }
}
