//! The bodies of a giant against its drawn body: each part's collider holds the drawn body it
//! carries, its surface lies on that body and not on a box around it, and its back is flat enough to
//! stand on.

use bevy::prelude::*;

use super::hull::hull;
use super::rig::{drawn, giant, torso};
use crate::life::body::frames;
use crate::space::footing::WALKABLE;

/// Metres by which a drawn point may lie outside the collider of its part.
const OUT: f32 = 0.01;

/// Share of the size of a part by which the surface of its collider may stand off its drawn body. A
/// box around a round body stands off it at its corners by more than a third of its size.
const OFF: f32 = 0.1;

/// Metres the collider of the back may stand over the highest drawn point under it.
const OVER: f32 = 0.15;

/// Returns the 26 directions from the middle of a cube to its faces, edges and corners.
fn directions() -> Vec<Vec3> {
    let axis = |n: i32| n as f32 - 1.0;
    (0..27)
        .map(|i| Vec3::new(axis(i % 3), axis(i / 3 % 3), axis(i / 9)))
        .filter(|way| *way != Vec3::ZERO)
        .map(Vec3::normalize)
        .collect()
}

/// Returns the middle of `points` and the largest extent of their box.
fn extent(points: &[Vec3]) -> (Vec3, f32) {
    let (low, high) = points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
            (low.min(*point), high.max(*point))
        });
    ((low + high) * 0.5, (high - low).max_element())
}

/// Every drawn point of the giant lies inside the collider of the part it moves with, so no part of
/// the drawn body can be walked into.
#[test]
fn every_drawn_point_lies_in_the_collider_of_its_part() {
    let species = giant();
    let mut met = 0;
    for points in drawn(&species).0 {
        let Some(shape) = hull(&points) else {
            continue;
        };
        for point in points.iter().step_by(7) {
            let out = shape.distance_to_point(Vec3::ZERO, Quat::IDENTITY, *point, true);
            assert!(out <= OUT, "a drawn point lies {out} m out of its collider");
            met += 1;
        }
    }
    assert!(met > 100, "only {met} drawn points");
}

/// The surface of the collider of every part the hide draws, met from 26 directions, lies within a
/// tenth of the size of the part from its drawn body: the robot never snags on air.
#[test]
fn the_colliders_lie_on_the_drawn_body() {
    let species = giant();
    let (all, hide) = drawn(&species);
    let parts = all.iter().enumerate().filter(|(i, _)| hide >> i & 1 == 1);
    for (index, points) in parts {
        let Some(shape) = hull(points) else {
            continue;
        };
        let (middle, size) = extent(points);
        for way in directions() {
            let from = middle + way * 2.0 * size;
            let hit = shape.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, -way, 4.0 * size, true);
            let Some((distance, _)) = hit else {
                continue;
            };
            let surface = from - way * distance;
            let near = points
                .iter()
                .map(|p| p.distance(surface))
                .fold(f32::MAX, f32::min);
            assert!(
                near <= OFF * size,
                "part {index}: {near} m off a body {size} m long"
            );
        }
    }
}

/// Straight down on the middle of its torso, the back of the giant at rest is walkable and lies on
/// the drawn back, not over it.
#[test]
fn the_back_of_a_giant_is_flat_enough_to_stand_on() {
    let species = giant();
    let index = torso(&species);
    let points = &drawn(&species).0[index];
    let shape = hull(points).expect("the torso is drawn");
    let (at, turn) = frames(&species.body.parts)[index];
    let from = at + Vec3::Y * 100.0;
    let hit = shape.cast_ray(at, turn, from, Vec3::NEG_Y, 200.0, true);
    let (distance, normal) = hit.expect("the back is under the ray");
    assert!(normal.y >= WALKABLE, "the back leans {normal}");
    let top = from.y - distance;
    let under = points.iter().map(|p| at + turn * *p);
    let near = under.filter(|p| Vec2::new(p.x - at.x, p.z - at.z).length() < 0.5);
    let drawn = near.map(|p| p.y).fold(f32::MIN, f32::max);
    assert!(
        top >= drawn - OUT,
        "the back {top} m sinks under the hide at {drawn} m"
    );
    assert!(
        top <= drawn + OVER,
        "the back {top} m floats over the hide at {drawn} m"
    );
}
