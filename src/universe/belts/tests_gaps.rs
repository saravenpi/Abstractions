//! Gap tests: rocks stay out of the Kirkwood gaps, inside the belt's edges, the Trojans gather
//! around their points and the Hildas keep their resonance.

use std::f64::consts::{PI, TAU};

use super::rig::{every, main_rank, plain, shaped};
use super::tune::{EDGES, GAPS, HILDA_LIBRATION, HILDA_SHARE, TROJAN_SHARE};
use super::{Asteroid, Belt, Family};

/// Returns how many of `axes` lie between `lo` and `hi`, per metre.
fn density(axes: &[f64], lo: f64, hi: f64) -> f64 {
    axes.iter().filter(|a| (lo..=hi).contains(*a)).count() as f64 / (hi - lo)
}

/// Returns the semi-major axes in metres of the rocks over 3 km of swarm `rank` of `belt`.
fn axes(belt: &Belt, rank: usize) -> Vec<f64> {
    let rocks = every(belt, 1..3).into_iter();
    let mine = rocks.filter(|r| (r.id.key >> 58) as usize == rank);
    mine.map(|r| r.orbit.axis).collect()
}

/// The main belt runs from the giant's 4:1 resonance to its 2:1: its edges stand in the ratio
/// of `(4 / 2)^(2/3)`.
#[test]
fn the_belt_ends_at_the_resonances() {
    let belt = Belt::of(&shaped());
    let swarm = &belt.swarms[main_rank(&belt)];
    let ratio = swarm.outer / swarm.inner;
    let resonant = (EDGES[0].0 / EDGES[1].0 * EDGES[1].1 / EDGES[0].1).powf(2.0 / 3.0);
    assert!(
        (ratio / resonant - 1.0).abs() < 1e-9,
        "{ratio} against {resonant}"
    );
}

/// More than 95 percent of the main belt's rocks lie outside every gap, all inside its edges,
/// and each Kirkwood gap holds under a tenth of the density just inside it.
#[test]
fn rocks_keep_out_of_the_gaps() {
    let belt = Belt::of(&shaped());
    let rank = main_rank(&belt);
    let swarm = &belt.swarms[rank];
    let axes = axes(&belt, rank);
    let outside = axes.iter().filter(|a| !swarm.cleared(**a)).count();
    let share = outside as f64 / axes.len() as f64;
    println!(
        "{} main belt rocks over 3 km, {:.2} % outside the gaps",
        axes.len(),
        100.0 * share
    );
    assert!(axes.len() > 1000, "{}", axes.len());
    assert!(share > 0.95, "{share}");
    assert!(
        axes.iter()
            .all(|a| swarm.inner <= *a && *a <= swarm.outer * (1.0 + 1e-9))
    );
    for (gap, &(turns, giant, _)) in swarm.gaps.iter().zip(GAPS.iter()) {
        let half = 0.5 * (gap.hi - gap.lo);
        let inside = density(&axes, gap.lo, gap.hi);
        let beside = density(&axes, gap.lo - 2.0 * half, gap.lo);
        println!("{turns}:{giant} gap {inside:.3e} per metre, beside it {beside:.3e}");
        assert!(
            inside <= 0.1 * beside,
            "{turns}:{giant}: {inside} against {beside}"
        );
    }
}

/// The Trojans share their giant's orbit, about half as many as the main belt, and nine in ten
/// lie within 30 degrees of the points 60 degrees ahead of and behind it.
#[test]
fn trojans_gather_at_their_points() {
    let belt = Belt::of(&shaped());
    let trojans = belt.swarms.iter().position(|s| s.family == Family::Trojans);
    let rank = trojans.expect("a shaped system has Trojans");
    let swarm = &belt.swarms[rank];
    assert_eq!(
        swarm.rocks,
        TROJAN_SHARE * belt.swarms[main_rank(&belt)].rocks
    );
    let rocks: Vec<_> = every(&belt, 1..3)
        .into_iter()
        .filter(|r| (r.id.key >> 58) as usize == rank)
        .collect();
    let near = |r: &&super::Asteroid| {
        let o = r.orbit;
        let along = o.node + o.periapsis + o.anomaly - swarm.lead;
        let off = PI - (along.rem_euclid(TAU) - PI).abs();
        (off - PI / 3.0).abs() < PI / 6.0
    };
    let close = rocks.iter().filter(near).count();
    println!(
        "{} Trojans over 3 km, {close} near their points",
        rocks.len()
    );
    assert!(rocks.len() > 100);
    assert!(rocks.iter().all(|r| r.orbit.axis == swarm.inner));
    assert!(close as f64 > 0.9 * rocks.len() as f64);
}

/// A system with no giant keeps one cold belt from its snow line out, flat and near circular.
#[test]
fn a_belt_without_a_giant_is_cold() {
    let belt = Belt::of(&plain());
    assert_eq!(belt.swarms.len(), 1);
    let swarm = &belt.swarms[0];
    assert_eq!(swarm.family, Family::Cold);
    assert!((swarm.inner - belt.snow).abs() < 1.0);
    let rocks = every(&belt, 1..3);
    assert!(!rocks.is_empty());
    for rock in &rocks {
        assert!(rock.orbit.eccentricity <= 0.06 + 1e-12, "{rock:?}");
        assert!(rock.orbit.inclination <= 0.06 + 1e-12, "{rock:?}");
    }
}

/// The Hildas share one orbit size, a hundredth as many as the main belt, and most keep the
/// resonant angle `3 lead - 2 longitude - periapsis` near 0, where an even spread would put under
/// half of them.
#[test]
fn hildas_keep_their_resonance() {
    let belt = Belt::of(&shaped());
    let hildas = belt.swarms.iter().position(|s| s.family == Family::Hildas);
    let rank = hildas.expect("a shaped system has Hildas");
    let swarm = &belt.swarms[rank];
    let main = belt.swarms[main_rank(&belt)].rocks;
    assert!((swarm.rocks / (HILDA_SHARE * main) - 1.0).abs() < 1e-12);
    let rocks: Vec<_> = every(&belt, 1..3)
        .into_iter()
        .filter(|r| (r.id.key >> 58) as usize == rank)
        .collect();
    let locked = |r: &&Asteroid| {
        let o = r.orbit;
        let peri = o.node + o.periapsis;
        let angle = 3.0 * swarm.lead - 2.0 * (peri + o.anomaly) - peri;
        PI - (angle.rem_euclid(TAU) - PI).abs() < 3.0 * HILDA_LIBRATION
    };
    let near = rocks.iter().filter(locked).count();
    println!("{} Hildas over 3 km, {near} locked", rocks.len());
    assert!(rocks.len() > 100);
    assert!(rocks.iter().all(|r| r.orbit.axis == swarm.inner));
    assert!(near as f64 > 0.75 * rocks.len() as f64);
}
