//! The flora of a cave stands on its wall: each place a crystal or a cap grows from is a vertex low on
//! a wall of the shell of the main tube, not open into an alcove, and the foot of a spire sinks into
//! the rock behind it.

use bevy::prelude::*;

use super::branch::Window;
use super::buf::ShellBuf;
use super::plan::CavePlan;
use super::rig::caves;
use super::ring::Grain;
use super::stand::{LOW_LEFT, LOW_RIGHT, perch};
use super::station::{SUB, stations};
use super::tube::sweep;
use crate::world::Terrain;

/// Asserts that every place flora stands in the cave of `plan` is a vertex of its shell, low on a
/// wall, beside no window of an alcove, facing into the cave, with a sunk foot behind the wall, and
/// returns how many there are.
fn check(plan: &CavePlan) -> usize {
    let grain = Grain::new(plan.kind, plan.seed);
    let mut buf = ShellBuf::default();
    let main = sweep(&mut buf, &plan.main_spine, (&grain, plan.seed));
    let swept = stations(&plan.main_spine);
    let windows: Vec<Window> = plan.alcoves.iter().map(Window::of).collect();
    let mut stood = 0;
    for i in 2..plan.main_spine.len() {
        let Some(stand) = perch(plan, (&swept, &grain), i, i % 2 == 0) else {
            continue;
        };
        let k = i * SUB;
        let on = |s: usize| buf.position(main.rings[k][s]).distance(stand.at) < 1.0e-4;
        let side = [LOW_RIGHT, LOW_LEFT].into_iter().find(|&s| on(s));
        let side = side.unwrap_or_else(|| panic!("node {i}: {:?} is on no wall vertex", stand.at));
        assert!(
            !windows.iter().any(|w| w.holds(k, side)),
            "node {i} stands in a window"
        );
        assert!(
            stand.inward.dot(swept[k].node.pos - stand.at) > 0.0,
            "node {i} faces the rock"
        );
        assert!(
            (stand.sunk(0.3) - stand.at).dot(stand.inward) < 0.0,
            "node {i} hangs in the air"
        );
        stood += 1;
    }
    stood
}

/// Flora stands on the wall in each of the first caves of a world, and there are places to stand.
#[test]
fn cave_flora_stands_on_the_wall() {
    let terrain = Terrain::new(42);
    let stood: usize = caves(&terrain, 4).iter().map(check).sum();
    assert!(stood > 8, "only {stood} places to stand");
}
