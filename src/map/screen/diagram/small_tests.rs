//! Tests of [`super::radial`] and system-map placement of asteroid belts and comets.

use super::radial;
use crate::computer::flat;
use crate::map::screen::diagram::lanes::system_lanes;
use crate::map::screen::diagram::system::{RIM, ring};
use crate::universe::{AU, Belt, Universe, comets};

/// Planet orbital radii land on their exact system ring, intermediate belt radii stay strictly
/// ordered between those rings, and outer cold belts or aphelion comets stay inside 1.
#[test]
fn radial_maps_orbits_and_outer_bodies_cleanly() {
    let orbits = [0.4 * AU, 1.0 * AU, 5.2 * AU];
    for (rank, &orbit) in orbits.iter().enumerate() {
        assert!((radial(orbit, &orbits) - ring(rank, orbits.len())).abs() < 1e-6);
    }
    let main = radial(2.7 * AU, &orbits);
    assert!(main > ring(1, orbits.len()) && main < ring(2, orbits.len()));
    let outer = radial(40.0 * AU, &orbits);
    assert!(outer > RIM && outer < 1.0);
}

/// Generated systems place belts and comets strictly inside the system chart square.
#[test]
fn system_belts_and_comets_fit_inside_chart() {
    let universe = Universe::new(42);
    let system = universe.system(universe.home().star);
    let mut orbits: Vec<f64> = system.planets.iter().map(|p| p.orbit_radius).collect();
    orbits.sort_by(f64::total_cmp);
    let belt = Belt::of(&system);
    assert!(!belt.swarms.is_empty());
    for swarm in &belt.swarms {
        assert!(radial(swarm.inner, &orbits) < 1.0);
        assert!(radial(swarm.outer, &orbits) < 1.0);
    }
    let all_comets = comets::of(&system);
    assert!(!all_comets.is_empty());
    for comet in &all_comets {
        let dir = flat(comet.orbit.position(0.0));
        let r = radial(f64::from(dir.length()), &orbits);
        assert!(r > 0.0 && r < 1.0);
    }
}

/// Every belt and every comet of the home system is one lane, the belts first. A belt keeps its
/// own orbit and a band that holds it, and a comet sits inside the chart with an orbit that
/// runs from its nearest to its farthest distance.
#[test]
fn every_belt_and_comet_is_one_lane() {
    let universe = Universe::new(42);
    let system = universe.system(universe.home().star);
    let lanes = system_lanes(&system, 0.0);
    let belts = Belt::of(&system).swarms;
    assert_eq!(lanes.len(), belts.len() + comets::of(&system).len());
    for (lane, swarm) in lanes.iter().zip(&belts) {
        assert_eq!(lane.metres, (swarm.inner, swarm.outer));
        assert!(lane.swarm.is_some() && lane.radii.0 < lane.radii.1);
    }
    for lane in &lanes[belts.len()..] {
        assert!(lane.swarm.is_none() && lane.at.length() > 0.0 && lane.at.length() < 1.0);
        assert!(lane.metres.0 <= lane.metres.1);
    }
}
