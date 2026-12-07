//! Tail mesh tests: the tails start at the nucleus, fade out, and their tubes are whole.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::comets::coma_reach;
use super::tails::{dust, ions, tube};
use super::tune::{COMA, TAIL_POINTS, TAIL_SIDES};
use crate::universe::Universe;

/// The dust tail starts at the nucleus with all its light and ends dark; the ion tail runs
/// straight along the ion direction.
#[test]
fn tails_start_at_the_nucleus_and_fade() {
    let u = Universe::new(1);
    let comet = u.comets(u.home().star)[0];
    let time = 1.0e7;
    let grains = dust(&comet, time);
    assert_eq!(grains.len(), TAIL_POINTS);
    assert!(grains[0].at.length() < 1.0);
    assert_eq!((grains[0].light, grains[TAIL_POINTS - 1].light), (1.0, 0.0));
    let line = ions(&comet, time);
    let toward = comet.ion_tail(time).as_vec3();
    let end = line[line.len() - 1].at;
    assert!(end.normalize().dot(toward) > 0.9999);
    assert!((end.length() / comet.ion_length() as f32 - 1.0).abs() < 1e-4);
}

/// A tube has a ring of vertices per knot, two triangles per side between rings, every index
/// inside the vertex list, and the light of each knot as the alpha of its ring.
#[test]
fn tubes_are_whole() {
    let u = Universe::new(2);
    let comet = u.comets(u.home().star)[0];
    let knots = dust(&comet, 3.0e7);
    let mesh = tube(&knots, TAIL_SIDES);
    let count = knots.len() * TAIL_SIDES as usize;
    assert_eq!(mesh.count_vertices(), count);
    let indices: Vec<usize> = mesh.indices().expect("a tube has indices").iter().collect();
    assert_eq!(indices.len(), (knots.len() - 1) * TAIL_SIDES as usize * 6);
    assert!(indices.iter().all(|&i| i < count));
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("a tube has vertex colours");
    };
    assert_eq!(colors[0][3], 1.0);
    assert_eq!(colors[count - 1][3], 0.0);
}

/// Every triangle of a tube winds counter-clockwise around the outward vertex normals so back-face
/// culling draws only the front half of the tail, and coma radius grows monotonically with activity.
#[test]
fn tubes_wind_outward_and_coma_scales_with_activity() {
    let u = Universe::new(2);
    let comet = u.comets(u.home().star)[0];
    let mesh = tube(&dust(&comet, 3.0e7), TAIL_SIDES);
    let VertexAttributeValues::Float32x3(pos) = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
    else {
        panic!("positions missing");
    };
    let VertexAttributeValues::Float32x3(norm) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap()
    else {
        panic!("normals missing");
    };
    let idx: Vec<usize> = mesh.indices().unwrap().iter().collect();
    for tri in idx.as_chunks::<3>().0 {
        let p = |i: usize| Vec3::from_array(pos[tri[i]]);
        let n = (Vec3::from_array(norm[tri[0]])
            + Vec3::from_array(norm[tri[1]])
            + Vec3::from_array(norm[tri[2]]))
            / 3.0;
        let face = (p(1) - p(0)).cross(p(2) - p(0));
        assert!(face.dot(n) > 0.0);
    }
    assert_eq!(coma_reach(0.0), 0.0);
    assert_eq!(coma_reach(1.0), COMA);
    assert!(coma_reach(0.25) < coma_reach(1.0));
    assert!(coma_reach(4.0) <= 2.0 * COMA);
}
