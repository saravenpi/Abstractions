//! Tests of the mind over deadly ground: an animal sent across the edge of a cliff or into water it
//! cannot wade stops or goes along it, and never crosses, whichever individual it is and wherever it
//! starts.

use bevy::math::Vec2;

use super::guide::wade;
use super::rig::{DT, Lab};
use super::tune::DROP;

/// Metres along x at which the plateau of the test ends.
const EDGE: f32 = 14.0;

/// Returns the ground of a plateau that ends at [`EDGE`] on a cliff falling 5 m per metre to 40 m down.
fn cliff(p: Vec2) -> f32 {
    (-5.0 * (p.x - EDGE)).clamp(-40.0, 0.0)
}

/// Returns the ground of a beach that goes down 0.2 m per metre from 2 m high, under a sea at 0.
fn beach(p: Vec2) -> f32 {
    2.0 - 0.2 * p.x
}

/// An animal whose place lies 50 m past the edge of a cliff, for 24 individuals starting at as many
/// places and with goals to both sides, never stands on ground lower than the step it takes down at
/// once, on any frame of 20 seconds. Before the mind it turned along the edge only once its next
/// stride was over it, and at a run its spring carried it over.
#[test]
fn a_walker_never_crosses_a_cliff() {
    for seed in 0..24_u64 {
        let side = seed as f32 - 12.0;
        let mut lab = Lab::new(seed, Vec2::new(0.0, side));
        let aim = Lab::aim(Vec2::new(EDGE + 50.0, -2.0 * side));
        let drop = DROP * lab.species.body.height.max(0.15);
        for frame in 0..600 {
            lab.step(&aim, &cliff);
            let under = cliff(lab.at());
            assert!(
                under >= -drop,
                "seed {seed}, frame {frame}: {under} m down the cliff at {}, step {drop} m",
                lab.at()
            );
        }
    }
}

/// An animal walking along a cliff towards a place on its own plateau still gets there: the edge beside
/// it closes the ways over it, not the way along it.
#[test]
fn a_walker_walks_along_a_cliff() {
    let mut lab = Lab::new(5, Vec2::new(EDGE - 2.0, 0.0));
    let goal = Vec2::new(EDGE - 2.0, 30.0);
    let aim = Lab::aim(goal);
    for _ in 0..(40.0 / DT) as usize {
        lab.step(&aim, &cliff);
        assert!(cliff(lab.at()) >= -0.01, "it left the plateau");
    }
    let left = lab.at().distance(goal);
    assert!(
        left < 2.0,
        "it stopped {left} m short of a place on its plateau"
    );
}

/// An animal whose place lies out at sea, for 16 individuals, never stands in water deeper than it
/// wades by more than 10 cm on any frame of 20 seconds, and keeps moving along the shore or stops on it.
#[test]
fn a_walker_never_enters_water_deeper_than_it_wades() {
    for seed in 0..16_u64 {
        let mut lab = Lab::new(seed, Vec2::new(0.0, seed as f32));
        lab.sea = 0.0;
        let deepest = wade(&lab.species) + 0.1;
        let aim = Lab::aim(Vec2::new(60.0, 20.0 - 3.0 * seed as f32));
        for frame in 0..600 {
            lab.step(&aim, &beach);
            let depth = -beach(lab.at());
            assert!(
                depth <= deepest,
                "seed {seed}, frame {frame}: in {depth} m of water, wades {deepest} m"
            );
        }
    }
}
