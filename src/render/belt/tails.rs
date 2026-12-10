//! The tails of a comet as tubes along their curves, in system axes from the nucleus.
//!
//! The dust tail follows the grains [`Comet::dust`] places, oldest last; the ion tail runs
//! straight along [`Comet::ion_tail`]. Each tube fades along its length through its vertex
//! alpha.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::tune::{ION_WIDTH, SPREAD, TAIL_POINTS};
use crate::universe::Comet;
use crate::universe::comets::tune::{DUST_AGE, DUST_BETA};

/// One point of a tail: where it lies from the nucleus in metres, in system axes, how wide the
/// tail is there and how much of its light is left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knot {
    /// Place in metres from the nucleus, in system axes.
    pub at: Vec3,
    /// Radius of the tail there, in metres.
    pub radius: f32,
    /// Share of the light left, 1 at the nucleus.
    pub light: f32,
}

/// Returns the knots of the dust tail of `comet` at `time` seconds: grains released over the
/// last [`DUST_AGE`] seconds scaled by how far the tail reaches, spread sideways at [`SPREAD`].
pub fn dust(comet: &Comet, time: f64) -> Vec<Knot> {
    let last = (TAIL_POINTS - 1) as f64;
    let span = DUST_AGE * comet.reach(time);
    let knot = |k: usize| {
        let share = k as f64 / last;
        let age = span * share * share;
        Knot {
            at: comet.dust(time, age, DUST_BETA).as_vec3(),
            radius: (0.35 * ION_WIDTH + SPREAD * age) as f32,
            light: (1.0 - share) as f32,
        }
    };
    (0..TAIL_POINTS).map(knot).collect()
}

/// Returns the knots of the ion tail of `comet` at `time` seconds: a straight line out along
/// the ion tail, widening a little.
pub fn ions(comet: &Comet, time: f64) -> Vec<Knot> {
    let toward = comet.ion_tail(time).as_vec3();
    let length = comet.ion_length(time) as f32;
    let knot = |share: f32| Knot {
        at: toward * length * share,
        radius: ION_WIDTH as f32 * (0.35 + 1.4 * share),
        light: 1.0 - share,
    };
    [0.0, 0.25, 0.5, 0.75, 1.0].map(knot).to_vec()
}

/// Returns the unit direction of a tail at knot `k`: from the knot before to the knot after.
fn heading(knots: &[Knot], k: usize) -> Vec3 {
    let after = knots[(k + 1).min(knots.len() - 1)].at;
    let before = knots[k.saturating_sub(1)].at;
    (after - before).normalize_or(Vec3::X)
}

/// The vertices of a tube: positions, outward normals and colours carrying the light as alpha.
type Rings = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>);

/// Returns the rings of a tube through `knots`, `sides` vertices around each.
fn rings(knots: &[Knot], sides: u32) -> Rings {
    let (mut positions, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    for (k, knot) in knots.iter().enumerate() {
        let (side, up) = heading(knots, k).any_orthonormal_pair();
        for s in 0..sides {
            let (sin, cos) = (std::f32::consts::TAU * s as f32 / sides as f32).sin_cos();
            let out = side * cos + up * sin;
            positions.push((knot.at + out * knot.radius).to_array());
            normals.push(out.to_array());
            colors.push([1.0, 1.0, 1.0, knot.light]);
        }
    }
    (positions, normals, colors)
}

/// Returns the triangles that join the rings of a tube of `rings` rings and `sides` sides, as
/// indices into its vertices.
fn quads(rings: usize, sides: u32) -> Vec<u32> {
    let ring = |k: u32, s: u32| k * sides + s % sides;
    (0..rings.saturating_sub(1) as u32)
        .flat_map(|k| {
            (0..sides).flat_map(move |s| {
                let (a, b) = (ring(k, s), ring(k, s + 1));
                let (c, d) = (ring(k + 1, s), ring(k + 1, s + 1));
                [a, b, c, b, d, c]
            })
        })
        .collect()
}

/// Returns one mesh holding a tube through each track, with `sides` vertices around each knot,
/// lit from inside: its vertex colour carries the light left as alpha.
pub fn tube(tracks: &[Vec<Knot>], sides: u32) -> Mesh {
    let (mut positions, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    let mut indices = Vec::new();
    for knots in tracks {
        let first = positions.len() as u32;
        let (p, n, c) = rings(knots, sides);
        positions.extend(p);
        normals.extend(n);
        colors.extend(c);
        indices.extend(quads(knots.len(), sides).into_iter().map(|i| first + i));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}
