//! Tests that the furniture of the habitat leaves room to live in: a path 1.2 m wide runs from the pad
//! where the robot wakes to the door, to the workbench and back to the pad, and the rooms stay within
//! their triangle budget.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::block::Block;
use super::habitat::{self, CRADLE, SIZE, THICK};
use super::plan::{draw, plan};
use super::tests::base;

/// Half the width in metres of the path a robot needs: the path is 1.2 m wide.
const LANE: f32 = 0.6;

/// Height in metres above the floor of the body of a robot, from its feet to the top of its head.
const STATURE: (f32, f32) = (0.05, 1.85);

/// Side in metres of a cell of the grid the path is looked for on.
const CELL: f32 = 0.1;

/// Most triangles the furniture of the rooms, the panes and the door leaf may have together: every box
/// chamfered, 44 triangles to a box where it had 12.
pub(super) const ROOMS_BUDGET: usize = 14_000;

/// Returns the low and the high corner of the box around `block`, in the frame it is given in.
fn bounds(block: &Block) -> (Vec3, Vec3) {
    let corners = block.corners();
    let lo = corners.iter().fold(Vec3::MAX, |a, c| a.min(*c));
    (lo, corners.iter().fold(Vec3::MIN, |a, c| a.max(*c)))
}

/// Returns the boxes around the solid boxes of the habitat of the world of `seed` that stand where a
/// body is, from its feet to its head, in the frame of the habitat, seen from above.
fn obstacles(seed: u64) -> Vec<(Vec2, Vec2)> {
    let (base, globe) = base(seed);
    let lot = base.lot(&globe);
    let back = habitat::pose(&lot).inverse();
    let boxes = draw(&lot)
        .blocks
        .into_iter()
        .map(|b| bounds(&b.moved(back)));
    let standing = boxes.filter(|(lo, hi)| hi.y > STATURE.0 && lo.y < STATURE.1);
    standing.map(|(lo, hi)| (lo.xz(), hi.xz())).collect()
}

/// Returns the number of cells across and along the floor inside the outer walls.
fn grid() -> (i32, i32) {
    let inner = SIZE.xz() - Vec2::splat(2.0 * THICK.0);
    ((inner.x / CELL) as i32 + 1, (inner.y / CELL) as i32 + 1)
}

/// Returns the point of the floor at the middle of the cell `(i, j)`.
fn point((i, j): (i32, i32)) -> Vec2 {
    let corner = -SIZE.xz() * 0.5 + Vec2::splat(THICK.0);
    corner + Vec2::new(i as f32, j as f32) * CELL
}

/// Returns the cell whose middle is nearest the point `at` of the floor.
fn cell(at: Vec2) -> (i32, i32) {
    let from = (at + SIZE.xz() * 0.5 - Vec2::splat(THICK.0)) / CELL;
    (from.x.round() as i32, from.y.round() as i32)
}

/// Returns the cells a robot reaches from `start` with [`LANE`] metres of room on every side, among
/// `blocked`, as one flag per cell, row by row.
fn reached(start: (i32, i32), blocked: &[(Vec2, Vec2)]) -> Vec<bool> {
    let (wide, deep) = grid();
    let free = |c: (i32, i32)| {
        let p = point(c);
        let gap = |&(lo, hi): &(Vec2, Vec2)| (lo - p).max(p - hi).max(Vec2::ZERO).length();
        blocked.iter().all(|b| gap(b) >= LANE)
    };
    let mut seen = vec![false; (wide * deep) as usize];
    let mut queue = VecDeque::from([start]);
    while let Some((i, j)) = queue.pop_front() {
        let inside = (0..wide).contains(&i) && (0..deep).contains(&j);
        if !inside || seen[(j * wide + i) as usize] || !free((i, j)) {
            continue;
        }
        seen[(j * wide + i) as usize] = true;
        queue.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
    }
    seen
}

/// On three worlds a path 1.2 m wide runs from the pad where the robot wakes to the floor inside the
/// door, to the floor before the workbench and to the berth by the door, through both passages.
#[test]
fn the_furniture_leaves_a_path_from_the_pad_to_every_room() {
    for seed in [1, 7, 42] {
        let seen = reached(cell(CRADLE), &obstacles(seed));
        let wide = grid().0;
        let goals = [
            ("door", Vec2::new(1.5, 3.4)),
            ("workbench", Vec2::new(-5.2, 0.0)),
        ];
        for (name, at) in goals
            .into_iter()
            .chain([("pad", CRADLE), ("hall", Vec2::new(1.5, 3.0))])
        {
            let (i, j) = cell(at);
            assert!(
                seen[(j * wide + i) as usize],
                "seed {seed}: no path to the {name}"
            );
        }
    }
}

/// The rooms keep to their budget: the furniture, the panes and the door leaf together stay under
/// [`ROOMS_BUDGET`] triangles in the one mesh of the furniture and the two of the panes and the leaf.
#[test]
fn the_rooms_keep_to_their_triangle_budget() {
    let (base, globe) = base(1);
    let plan = plan(&base.lot(&globe));
    let count = |mesh: &Mesh| mesh.count_vertices() / 3;
    let rooms = count(&plan.inside) + count(&plan.glass) + count(&plan.leaf);
    eprintln!("{rooms} triangles in the rooms");
    assert!(
        (4_000..ROOMS_BUDGET).contains(&rooms),
        "{rooms} triangles in the rooms"
    );
}
