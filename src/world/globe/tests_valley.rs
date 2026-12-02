//! Tests of the river valleys: the painted bed never climbs over a hill on the course, and a reader too
//! coarse for a channel still sees the valley and finds the bed.

use super::Globe;
use super::Grain;
use super::tests_flows::{aside, flows};
use crate::universe::STANDARD_GRAVITY;
use crate::world::SEA_LEVEL;

/// Seeds of the two home planets the rivers are read on.
const SEEDS: [u64; 2] = [42, 7];

/// Across the painted bed of every river of two home planets, the ground lies no higher than the water
/// upstream of it: the bed runs over no bump, whatever hills the fine ground raises over the region grid.
#[test]
fn river_beds_never_climb_over_a_bump() {
    let mut checked = 0;
    for seed in SEEDS {
        let globe = Globe::new(seed, 6000.0, STANDARD_GRAVITY);
        let radius = globe.radius();
        let rivers = flows(&globe);
        let courses = rivers.iter().flat_map(|f| f.nodes.windows(3));
        for w in courses.filter(|w| w[1].height > SEA_LEVEL + 2.0) {
            for side in [0.8, -0.8].map(|k| f64::from(w[1].half) * k) {
                let h = globe.height(aside(w[1].dir, w[2].dir, side, radius));
                assert!(
                    h <= w[0].height + 0.05,
                    "{h} m over water at {} m",
                    w[0].height
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 20, "only {checked} points in river beds");
}

/// A reader too coarse for a channel sees the valley: on the course of every river of two home planets the
/// ground it reads lies no higher than the water there, and it finds the bed 20 m to the side of the course
/// when it widens the bed to 24 m on each side.
#[test]
fn a_coarse_reader_sees_the_valleys() {
    let mut checked = 0;
    for seed in SEEDS {
        let globe = Globe::new(seed, 6000.0, STANDARD_GRAVITY);
        let radius = globe.radius();
        let rivers = flows(&globe);
        let courses = rivers.iter().flat_map(|f| f.nodes.windows(2));
        for w in courses.filter(|w| w[0].height > SEA_LEVEL + 2.0) {
            let h = globe.height_seen(w[0].dir, Grain::Mid);
            assert!(
                h <= w[0].height + 0.05,
                "{h} m over water at {} m",
                w[0].height
            );
            let beside = aside(w[0].dir, w[1].dir, 20.0, radius);
            assert!(globe.mark(beside, 24.0).is_some(), "{:?}", w[0]);
            checked += 1;
        }
    }
    assert!(checked > 20, "only {checked} river points");
}
