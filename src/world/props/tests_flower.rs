//! Checks that every flower is built in the triangles the budget counts for it, that its rule leaves a
//! centre, that its stem bows, and that it is built the same every time.

use bevy::prelude::*;

use super::{FLOWER_TRIS, RULES, TALL, flower, spare};
use crate::world::propmesh::Plant;
use crate::world::props::small_tris;
use crate::world::scatter::Placement;
use crate::world::shapes::FlatMesh;
use crate::world::solids::tests::triangles;

/// The flowers, in the order of their rules.
const FLOWERS: [Plant; 6] = [
    Plant::Poppy,
    Plant::Daisy,
    Plant::Buttercup,
    Plant::Bluebell,
    Plant::Pink,
    Plant::Orchid,
];

/// Returns a flower of kind `plant` at the origin, at scale `scale`.
fn placed(plant: Plant, scale: f32) -> Placement {
    Placement {
        pos: Vec3::ZERO,
        yaw: 0.7,
        scale,
        plant,
        variant: 0,
        lean: Vec2::ZERO,
    }
}

/// Returns every corner of flower `p` built as number `i` of its chunk, three per triangle.
fn built(i: usize, p: &Placement) -> Vec<Vec3> {
    let mut m = FlatMesh::default();
    flower(&mut m, i, p, 1.0);
    let tris = triangles(&m.into_mesh());
    tris.into_iter().flatten().collect()
}

/// Every flower is as many triangles as the budget of the ground cover counts for it, and the same ones when
/// it is built again.
#[test]
fn every_flower_is_built_in_its_budget() {
    for plant in FLOWERS {
        let p = placed(plant, 1.0);
        let corners = built(3, &p);
        assert_eq!(corners.len(), 3 * FLOWER_TRIS, "{plant:?}");
        assert_eq!(small_tris(&p), FLOWER_TRIS, "{plant:?}");
        assert_eq!(corners, built(3, &p), "{plant:?} is built the same twice");
    }
}

/// The petals of every rule leave at least two triangles and at most six for the centre.
#[test]
fn every_rule_leaves_a_centre() {
    for rule in &RULES {
        let left = spare(rule);
        assert!((2..=6).contains(&left), "{:?} leaves {left}", rule.2);
    }
}

/// A flower stands on the ground, its head is at its height, and its stem bows: its top, the last corner of
/// its stem, is not straight over its foot. A flower twice the scale is twice as big.
#[test]
fn a_flower_stands_bowed_at_its_height() {
    for plant in FLOWERS {
        let corners = built(1, &placed(plant, 1.0));
        let low = corners.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let high = corners.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert_eq!(low, 0.0, "{plant:?} stands on the ground");
        assert!(
            (TALL - 0.06..TALL + 0.12).contains(&high),
            "{plant:?} is {high} m tall"
        );
        let top = corners[11];
        assert!(top.xz().length() > 0.02, "{plant:?} stands straight");
        let big = built(1, &placed(plant, 2.0));
        assert!(
            (big[11] - top * 2.0).length() < 1e-4,
            "{plant:?} grows by its scale"
        );
    }
}
