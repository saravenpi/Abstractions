//! The shape of a coarser level over a detail chunk: what the mesh of a finer level morphs to, so a
//! chunk that changes level moves nothing on the screen.
//!
//! Both meshes are stored in the frame of the chunk, whose `y` is up. Every vertex of the finer mesh
//! moves up or down onto the surface the coarser mesh draws over the same spot, turns to the normal
//! that surface has there and takes its colour, read on the coarser triangle that holds the middle
//! of its own triangle. A skirt moves by as much as the ground it hangs from. Only the meshes are
//! read, not how they were built, so it holds for any vertex layout.

use bevy::mesh::morph::MorphAttributes;
use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

/// Buckets along one side of the grid that finds the triangle under a point.
const SIDE: usize = 16;

/// Least area in square metres of a triangle seen from above that counts as ground: a skirt hangs
/// straight down and covers none.
const FLAT: f32 = 1.0e-4;

/// A triangle under a point, and where the point lies on it, as the weights of its three corners.
type Hit = (usize, Vec3);

/// The triangles of a mesh seen from above, with a grid that finds the one under a point.
struct Sheet {
    /// The vertices.
    points: Vec<Vec3>,
    /// The normal of every vertex.
    normals: Vec<Vec3>,
    /// The colour coordinates of every vertex.
    uvs: Vec<[f32; 2]>,
    /// Every triangle, by its corners.
    all: Vec<[usize; 3]>,
    /// The triangles that cover ground, by their corners.
    tris: Vec<[usize; 3]>,
    /// The low corner of the grid, seen from above.
    low: Vec2,
    /// The size of one bucket.
    cell: Vec2,
    /// The triangles that reach into each bucket, bucket `(i, j)` at `i * SIDE + j`.
    buckets: Vec<Vec<usize>>,
}

/// Returns the weights of the corners `a`, `b` and `c` at point `p`: 1 on a corner, 0 on the side
/// across it, below 0 past that side.
fn weights([a, b, c]: [Vec2; 3], p: Vec2) -> Vec3 {
    let whole = (b - a).perp_dot(c - a);
    let u = (b - p).perp_dot(c - p) / whole;
    let v = (c - p).perp_dot(a - p) / whole;
    Vec3::new(u, v, 1.0 - u - v)
}

impl Sheet {
    /// Reads `mesh`, or nothing when it lacks positions, normals or colour coordinates.
    fn of(mesh: &Mesh) -> Option<Self> {
        let vectors = |id: MeshVertexAttribute| {
            let values = mesh.attribute(id)?.as_float3()?;
            Some(values.iter().map(|v| Vec3::from(*v)).collect::<Vec<Vec3>>())
        };
        let (points, normals) = (
            vectors(Mesh::ATTRIBUTE_POSITION)?,
            vectors(Mesh::ATTRIBUTE_NORMAL)?,
        );
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return None;
        };
        let order: Vec<usize> = match mesh.indices() {
            Some(indices) => indices.iter().collect(),
            None => (0..points.len()).collect(),
        };
        let all: Vec<[usize; 3]> = order.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        let mut sheet = Sheet {
            points,
            normals,
            uvs: uvs.clone(),
            all,
            tris: Vec::new(),
            low: Vec2::ZERO,
            cell: Vec2::ONE,
            buckets: vec![Vec::new(); SIDE * SIDE],
        };
        sheet.fill();
        Some(sheet)
    }

    /// Lays the grid over the vertices, keeps the triangles that cover ground and puts each in the
    /// buckets its box reaches.
    fn fill(&mut self) {
        let (low, high) = self
            .points
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(l, h), p| {
                (l.min(p.xz()), h.max(p.xz()))
            });
        (self.low, self.cell) = (low, ((high - low) / SIDE as f32).max(Vec2::splat(1.0e-3)));
        let top = |t: &[usize; 3]| t.map(|v| self.points[v].xz());
        let ground = |t: &&[usize; 3]| {
            let [a, b, c] = top(t);
            (b - a).perp_dot(c - a).abs() * 0.5 > FLAT
        };
        let tris: Vec<[usize; 3]> = self.all.iter().filter(ground).copied().collect();
        let spans: Vec<(UVec2, UVec2)> = tris
            .iter()
            .map(|t| {
                let [a, b, c] = top(t);
                (self.slot(a.min(b).min(c)), self.slot(a.max(b).max(c)))
            })
            .collect();
        for (k, (from, to)) in spans.into_iter().enumerate() {
            for i in from.x..=to.x {
                (from.y..=to.y).for_each(|j| self.buckets[i as usize * SIDE + j as usize].push(k));
            }
        }
        self.tris = tris;
    }

    /// Returns the bucket that holds `p`, the nearest one for a point outside the grid.
    fn slot(&self, p: Vec2) -> UVec2 {
        ((p - self.low) / self.cell)
            .floor()
            .as_uvec2()
            .min(UVec2::splat(SIDE as u32 - 1))
    }

    /// Returns the triangle under `p` and the weights of its corners there: the one that holds it, or
    /// for a point off the ground the one it lies nearest past the side of.
    fn under(&self, p: Vec2) -> Option<Hit> {
        let s = self.slot(p);
        let fit = |k: usize| (k, weights(self.tris[k].map(|v| self.points[v].xz()), p));
        let best = |a: &Hit, b: &Hit| a.1.min_element().total_cmp(&b.1.min_element());
        let bucket = &self.buckets[s.x as usize * SIDE + s.y as usize];
        let near = bucket.iter().map(|k| fit(*k)).max_by(best);
        near.or_else(|| (0..self.tris.len()).map(fit).max_by(best))
    }

    /// Returns the height, the normal and the colour coordinates of the surface at `hit`: the height
    /// on the plane of the triangle, the normal blended between its corners, and the colour of the
    /// corner it lies nearest.
    fn surface(&self, (k, w): Hit) -> (f32, Vec3, [f32; 2]) {
        let [a, b, c] = self.tris[k];
        let height = w.dot(Vec3::new(
            self.points[a].y,
            self.points[b].y,
            self.points[c].y,
        ));
        let normal = self.normals[a] * w.x + self.normals[b] * w.y + self.normals[c] * w.z;
        let nearest = [(w.x, a), (w.y, b), (w.z, c)]
            .into_iter()
            .max_by(|x, y| x.0.total_cmp(&y.0));
        let uv = self.uvs[nearest.map_or(a, |(_, v)| v)];
        (height, normal.normalize_or(Vec3::Y), uv)
    }

    /// Returns how vertex `v` of this sheet moves onto triangle `k` of `over`, and the colour it
    /// takes there. It moves straight up or down by the height between the ground under it in each,
    /// so a skirt moves with the edge it hangs from.
    fn shift(&self, v: usize, over: &Sheet, k: usize) -> (MorphAttributes, [f32; 2]) {
        let p = self.points[v];
        let ground = self.under(p.xz()).map_or(p.y, |hit| self.surface(hit).0);
        let corners = over.tris[k].map(|c| over.points[c].xz());
        let (height, normal, uv) = over.surface((k, weights(corners, p.xz())));
        let turn = normal - self.normals[v];
        let attributes = MorphAttributes::new(Vec3::Y * (height - ground), turn, Vec3::ZERO);
        (attributes, uv)
    }
}

/// Returns `fine` with the shape `coarse` draws as its morph target, and the colours of `coarse` as
/// its second uv set, which the ground shader reads for a mesh with a morph target: drawn at factor 1
/// it is `coarse`, vertex for vertex. Both are meshes of the same chunk in its frame, with their CPU
/// data. Nothing when either lacks positions, normals or colours.
pub fn morph_toward(fine: &Mesh, coarse: &Mesh) -> Option<Mesh> {
    let (own, over) = (Sheet::of(fine)?, Sheet::of(coarse)?);
    let count = own.points.len();
    let mut targets = vec![MorphAttributes::default(); count];
    let mut colours = vec![[0.0f32; 2]; count];
    for tri in own.all.clone() {
        let middle = tri.iter().map(|v| own.points[*v].xz()).sum::<Vec2>() / 3.0;
        let Some((k, _)) = over.under(middle) else {
            continue;
        };
        for v in tri {
            (targets[v], colours[v]) = own.shift(v, &over, k);
        }
    }
    let mut mesh = fine.clone();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, colours);
    mesh.set_morph_targets(targets);
    Some(mesh)
}
