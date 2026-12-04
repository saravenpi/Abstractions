//! Tests of the ops: replaying a log gives the same points however and wherever it is replayed.

use bevy::prelude::*;

use super::brick::{Brick, matter, origin};
use super::op::{Mode, Op, span};
use super::tune::{BRICK, REGION, STEPS};

/// Returns flat ground eight cells high, soil under stone from four cells down.
fn ground(p: IVec3) -> (i8, u8) {
    let d = ((p.y - 8) * STEPS).clamp(-127, 127) as i8;
    (d, if p.y < 4 { matter::STONE } else { matter::SOIL })
}

/// Returns a log of every kind of op with a shape.
fn log() -> Vec<Op> {
    vec![
        Op::Sphere {
            centre_q4: [33, 30, 29],
            r_q4: 19,
        },
        Op::Box {
            min: [2, 3, 2],
            max: [9, 12, 6],
            mode: Mode::Carve,
        },
        Op::Level {
            centre: [12, 6, 12],
            radius: 3,
            fill: matter::STONE,
        },
        Op::Box {
            min: [5, 4, 5],
            max: [7, 6, 7],
            mode: Mode::Fill(matter::SOIL),
        },
    ]
}

/// Applying the ops one by one to a stored brick, and folding them over each point of a fresh one,
/// give the same brick, and the log shifted by a region gives the same points in the next region.
#[test]
fn replay_is_deterministic() {
    let ops = log();
    let folded = |p: IVec3| ops.iter().fold(ground(p), |point, op| op.edit(p, point));
    let mut stepped = Brick::of(IVec3::ZERO, ground);
    let changed: Vec<bool> = ops
        .iter()
        .map(|op| op.apply(IVec3::ZERO, &mut stepped))
        .collect();
    assert!(changed.iter().all(|changed| *changed));
    assert_eq!(stepped, Brick::of(IVec3::ZERO, folded));
    assert_eq!(
        Brick::of(IVec3::ZERO, folded),
        Brick::of(IVec3::ZERO, folded)
    );
    let by = IVec3::new(-REGION, 0, 0);
    let moved: Vec<Op> = ops.iter().map(|op| op.shifted(by)).collect();
    let low = origin(IVec3::ZERO);
    for p in span(low, low + IVec3::splat(BRICK - 1)) {
        let there = moved
            .iter()
            .fold(ground(p), |point, op| op.edit(p + by, point));
        assert_eq!(there, folded(p), "{p}");
    }
}
