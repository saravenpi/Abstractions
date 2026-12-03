//! Checks what sets each placed plant apart: two plants of one look in one chunk differ in colour, the same
//! plant is the same every time, and a crown bends while the foot of its trunk stays put.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::near_props_on;
use super::own::Own;
use super::sheet::Sheet;
use crate::world::propmesh::Plant;
use crate::world::propmesh::tune::{BEND, HUE, VALUE};
use crate::world::scatter::{Placement, Rig};

/// Returns an oak of home placed at `x` metres along chart x.
fn oak(x: f32) -> Placement {
    Placement {
        pos: Vec3::new(x, 0.0, 0.0),
        yaw: 0.0,
        scale: 1.0,
        plant: Plant::Oak,
        variant: 1,
        lean: Vec2::ZERO,
    }
}

/// Two oaks of one look in one chunk merge into leaves of different colours, corner for corner.
#[test]
fn two_plants_of_one_look_differ_in_tint() {
    let near = near_props_on(&[oak(-8.0), oak(8.0)], &Rig::PLAIN, Vec3::ZERO);
    let leaf = near.leaf.expect("oaks have leaves");
    let Some(VertexAttributeValues::Float32x4(colours)) = leaf.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("leaves carry colours");
    };
    let (first, second) = colours.split_at(colours.len() / 2);
    let apart = first
        .iter()
        .zip(second)
        .filter(|(a, b)| (0..3).any(|i| (a[i] - b[i]).abs() > 0.01 * a[i].max(1e-3)))
        .count();
    assert!(
        apart * 2 > first.len(),
        "{apart} of {} corners differ",
        first.len()
    );
}

/// A plant gets the same tint and bend every time, within the ranges of its tuning.
#[test]
fn every_plant_keeps_its_own() {
    for k in 0..200 {
        let p = oak(k as f32 * 0.37 - 30.0);
        let own = Own::of(&p);
        assert_eq!(own, Own::of(&p));
        let most = (1.0 + VALUE) * (1.0 + HUE) + 1e-4;
        assert!(
            own.leaf.iter().all(|c| (0.75..=most).contains(c)),
            "{own:?}"
        );
        assert!(own.wood.iter().all(|c| (0.9..=1.06).contains(c)), "{own:?}");
        assert!(
            own.bend.length() <= BEND + 1e-6 && own.bend.y == 0.0,
            "{own:?}"
        );
    }
}

/// Laid with a bend, a corner on the ground stays where it was and one up the crown moves by the bend times
/// the square of its height, scaled with the plant.
#[test]
fn a_crown_bends_and_its_foot_stays() {
    let mut one = Sheet::default();
    for y in [0.0, 4.0] {
        one.corner(Vec3::Y * y, [Vec3::X, Vec3::Y, Vec3::Z], [0.0; 2], [0.5; 3]);
    }
    let mut laid = Sheet::default();
    let bend = Vec3::X * 0.01;
    laid.lay(
        &one,
        (Vec3::ZERO, Quat::IDENTITY),
        2.0,
        ([1.0, 0.5, 2.0], bend),
    );
    assert_eq!(laid.points[0], [0.0; 3]);
    let top = Vec3::from(laid.points[1]);
    assert!(top.distance(Vec3::new(0.32, 8.0, 0.0)) < 1e-5, "{top}");
    assert_eq!(laid.colours[1], [0.5, 0.25, 1.0, 1.0]);
}
