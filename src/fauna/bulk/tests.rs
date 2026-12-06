//! The bodies of a giant against its drawn body: each part's collider holds the drawn body it
//! carries, its surface stands nowhere out of that body as a box around it would, and its back is
//! flat enough to stand on.

use bevy::prelude::*;

use super::hull::hull;
use super::rig::{drawn, giant, skin, torso};
use crate::life::body::frames;
use crate::player::BODY_RADIUS;
use crate::space::footing::WALKABLE;

/// Metres by which a drawn point may lie outside the collider of its part.
const OUT: f32 = 0.01;

/// Share of the size of a part by which the surface of its collider may stand out of its drawn body,
/// and never less than the radius of the robot, whose round body cannot reach into a dip of hide as
/// small as itself, such as between the toes of a small foot. A box around a round body stands out
/// of it at its corners by more than a third of its size.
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

/// Returns how far `surface` stands out of the drawn body whose skin has the points and outward
/// normals `skin`: its distance to the nearest point of the skin when it lies on the outer side of
/// it, else nothing. A face of a collider that closes the open end of a part, where the hide runs on
/// over the joint into the next part, lies inside the body: it is no air to stand on.
fn outward(skin: &[(Vec3, Vec3)], surface: Vec3) -> f32 {
    let nearest = skin.iter().min_by(|a, b| {
        let (a, b) = (a.0.distance_squared(surface), b.0.distance_squared(surface));
        a.total_cmp(&b)
    });
    nearest
        .filter(|(point, normal)| (surface - *point).dot(*normal) > 0.0)
        .map_or(0.0, |(point, _)| point.distance(surface))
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

/// The surface of the collider of every part the hide draws, met from 26 directions, stands out of
/// its drawn body by at most a tenth of the size of the part: the robot never stands on air.
#[test]
fn the_colliders_lie_on_the_drawn_body() {
    let species = giant();
    let ((all, hide), skins) = (drawn(&species), skin(&species));
    let parts = all.iter().zip(&skins).enumerate();
    for (index, (points, skin)) in parts.filter(|(i, _)| hide >> i & 1 == 1) {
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
            let out = outward(skin, from - way * distance);
            assert!(
                out <= (OFF * size).max(BODY_RADIUS),
                "part {index}: {out} m out of a body {size} m long"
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
