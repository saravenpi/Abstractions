//! Tests of the shapes of the flecks: a chunk is an irregular chip, never a cube, and no two chips are
//! alike; a spark and an untagged drop become soft streaks, a drop of blood stays a fleck.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::Fling;
use super::pool::chip;
use super::streak::streak;
use super::tune::CHIPS;
use crate::effects::Look;

/// Returns the distinct corners of `mesh`, to a tenth of a millimetre.
fn corners(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a chip has positions");
    };
    let mut seen: Vec<Vec3> = Vec::new();
    for p in all.iter().map(|p| Vec3::from_array(*p)) {
        if !seen.iter().any(|q| q.distance(p) < 1e-4) {
            seen.push(p);
        }
    }
    seen
}

/// Every chip has more corners than a cube, at uneven distances from its middle, and is flatter one
/// way than another; the chips differ from one another.
#[test]
fn fleck_chips_are_irregular_and_not_cubes() {
    let shapes: Vec<Vec<Vec3>> = (0..CHIPS as u32).map(|k| corners(&chip(k))).collect();
    for shape in &shapes {
        assert!(shape.len() > 8, "{} corners", shape.len());
        let reach: Vec<f32> = shape.iter().map(|p| p.length()).collect();
        let near = reach.iter().copied().fold(f32::MAX, f32::min);
        let far = reach.iter().copied().fold(0.0, f32::max);
        assert!(far > 1.15 * near, "radii {near}..{far}");
        let span = shape.iter().fold(Vec3::ZERO, |m, p| m.max(p.abs()));
        assert!(span.max_element() > 1.1 * span.min_element(), "span {span}");
    }
    for (a, b) in shapes.iter().zip(shapes.iter().skip(1)) {
        assert!(a.iter().zip(b).any(|(p, q)| p.distance(*q) > 1e-3));
    }
}

/// Returns a fleck thrown level at five metres a second, of `colour`, wet or not, tagged or not.
fn thrown(colour: [f32; 3], wet: bool, tag: Option<u16>) -> Fling {
    Fling {
        at: Vec3::Y,
        velocity: Vec3::X * 5.0,
        radius: 0.006,
        colour,
        wet,
        tag,
        ground: Some((Vec3::ZERO, Vec3::Y)),
    }
}

/// A glowing fleck becomes a spark streak under 1 in colour, a wet untagged drop a glossy drop streak,
/// and a drop of blood and a chunk stay flecks.
#[test]
fn sparks_and_untagged_drops_become_streaks() {
    let spark = streak(&thrown([8.0, 4.0, 1.0], false, None), None).expect("a spark streak");
    assert_eq!(spark.look, Look::Spark);
    assert!(spark.colour.iter().all(|c| *c <= 1.0) && spark.colour[0] == 1.0);
    let drop = streak(&thrown([0.5, 0.6, 0.4], true, None), None).expect("a drop streak");
    assert!(matches!(drop.look, Look::Drop(wet) if wet > 0.5));
    assert!(streak(&thrown([0.5, 0.0, 0.0], true, Some(3)), None).is_none());
    let mut chunk = thrown([0.4, 0.4, 0.4], false, None);
    chunk.radius = 0.05;
    assert!(streak(&chunk, None).is_none());
}
