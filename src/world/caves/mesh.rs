//! Merged procedural cave shell mesh (14-sided organic rings, the wall ring of the mouth, boulders,
//! stalactites, stalagmites) and matching Avian3d trimesh collider.

use std::f32::consts::TAU;

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::details::add_details;
use super::kind::CaveKind;
use super::mouth::{Rim, throat, wall};
use super::plan::{CavePlan, SpineNode};
use crate::universe::hash::child;

/// Number of vertices around each tunnel or cavern cross-section ring.
pub const RING_SIDES: usize = 14;

/// The vertices of one cross-section ring, from the right wall over the roof to the left wall and the floor.
pub type Ring = [Vec3; RING_SIDES];

/// Metres above the entrance of the point every triangle of the wall of a mouth faces.
const FUNNEL: f32 = 4.0;

/// Triangle soup builder for one merged cave shell and its trimesh collider.
#[derive(Default)]
pub(super) struct ShellBuf {
    /// Vertex positions in cave tangent frame.
    positions: Vec<[f32; 3]>,
    /// Flat per-face normals.
    normals: Vec<[f32; 3]>,
    /// Linear RGBA vertex colours.
    colors: Vec<[f32; 4]>,
    /// Collider vertex positions.
    col_verts: Vec<Vec3>,
    /// Collider triangle indices.
    col_tris: Vec<[u32; 3]>,
}

/// Returns the linear RGBA colour of the rock of a cave of `kind` at `pos` and ring vertical factor
/// `sy`: pale limestone, black basalt, blue ice, dark wet sea rock, red sandstone or grotto slate.
pub(super) fn rock_color(kind: CaveKind, pos: Vec3, seed: u64, sy: f32) -> [f32; 4] {
    let base = match kind {
        CaveKind::Karst => [0.31, 0.29, 0.25],
        CaveKind::LavaTube => [0.09, 0.08, 0.08],
        CaveKind::Ice => [0.52, 0.64, 0.72],
        CaveKind::Sea => [0.14, 0.18, 0.18],
        CaveKind::Crevice => [0.32, 0.19, 0.13],
        CaveKind::Grotto => [0.18, 0.17, 0.23],
    };
    let wave = (pos.x * 0.37 + pos.y * 0.53 + pos.z * 0.41 + (seed % 97) as f32).sin();
    let ao = if sy < -0.2 {
        0.88
    } else {
        0.96 - sy.max(0.0) * 0.16
    };
    let tone = (ao + wave * 0.08).clamp(0.55, 1.15);
    LinearRgba::from(Color::srgb(base[0] * tone, base[1] * tone, base[2] * tone)).to_f32_array()
}

/// Computes the 14-sided organic ring vertices around `node` with a flattened walkable floor.
fn ring_verts(node: SpineNode, tangent: Vec3, seed: u64) -> Ring {
    let right = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(tangent).normalize_or(Vec3::Y);
    let phase = (seed % 251) as f32 * 0.1;
    std::array::from_fn(|s| {
        let theta = TAU * s as f32 / RING_SIDES as f32;
        let (cx, raw_sy) = (theta.cos(), theta.sin());
        let sy = if raw_sy < -0.25 {
            -0.25 + (raw_sy + 0.25) * 0.22
        } else {
            raw_sy
        };
        let p = node.pos + right * (cx * node.rx) + up * (sy * node.ry);
        let n = (p.x * 0.45 + phase).sin() * (p.z * 0.43 - phase).cos() + (p.y * 0.6).sin() * 0.5;
        let scale = 1.0 + n * if raw_sy < -0.2 { 0.04 } else { 0.18 };
        node.pos + right * (cx * node.rx * scale) + up * (sy * node.ry * scale)
    })
}

/// Emits one triangle oriented so its normal agrees with `hint`.
pub(super) fn push_tri(
    buf: &mut ShellBuf,
    (a, b, c): (Vec3, Vec3, Vec3),
    hint: Vec3,
    col: [f32; 4],
) {
    let raw = (b - a).cross(c - a);
    let (v1, v2, n) = if raw.dot(hint) >= 0.0 {
        (b, c, raw.normalize_or(Vec3::Y))
    } else {
        (c, b, (-raw).normalize_or(Vec3::Y))
    };
    let idx = buf.col_verts.len() as u32;
    buf.col_verts.extend([a, v1, v2]);
    buf.col_tris.push([idx, idx + 1, idx + 2]);
    buf.positions
        .extend([a.to_array(), v1.to_array(), v2.to_array()]);
    buf.normals.extend([n.to_array(); 3]);
    buf.colors.extend([col; 3]);
}

/// Returns the ring of every node of `spine`, each across the way the spine runs there.
fn spine_rings(spine: &[SpineNode], seed: u64) -> Vec<Ring> {
    let last = spine.len().saturating_sub(1);
    (0..spine.len())
        .map(|k| {
            let along = spine[(k + 1).min(last)].pos - spine[k.saturating_sub(1)].pos;
            ring_verts(spine[k], along.normalize_or(Vec3::Z), seed)
        })
        .collect()
}

/// Joins rings `a` and `b` with two triangles per side. They face `mid`, a point inside the tube
/// between the two, or without one the side their winding gives: the inside, for rings that both
/// turn from the right wall over the roof, with `b` the one further in.
fn skin(
    buf: &mut ShellBuf,
    (a, b): (&Ring, &Ring),
    mid: Option<Vec3>,
    (kind, seed): (CaveKind, u64),
) {
    for s in 0..RING_SIDES {
        let t = (s + 1) % RING_SIDES;
        let (p, q, r, w) = (a[s], a[t], b[s], b[t]);
        let rise = (TAU * s as f32 / RING_SIDES as f32).sin();
        let col = rock_color(kind, (p + w) * 0.5, seed, rise);
        for tri in [(p, q, w), (p, w, r)] {
            let wound = (tri.1 - tri.0).cross(tri.2 - tri.0);
            let hint = mid.map_or(wound, |mid| mid - (p + q + r + w) * 0.25);
            push_tri(buf, tri, hint, col);
        }
    }
}

/// Extrudes inward-facing 14-sided tunnel rings along `spine`, closes the far end cap and returns
/// the first ring, which stays open.
fn extrude_spine(
    buf: &mut ShellBuf,
    spine: &[SpineNode],
    kind: CaveKind,
    seed: u64,
) -> Option<Ring> {
    let rings = spine_rings(spine, seed);
    for k in 0..rings.len().saturating_sub(1) {
        let mid = (spine[k].pos + spine[k + 1].pos) * 0.5;
        skin(buf, (&rings[k], &rings[k + 1]), Some(mid), (kind, seed));
    }
    if let (Some(last), Some(ring)) = (spine.last(), rings.last()) {
        let col = rock_color(kind, last.pos, seed, 0.0);
        let hint = spine[spine.len().saturating_sub(2)].pos - last.pos;
        for s in 0..RING_SIDES {
            push_tri(
                buf,
                (ring[s], ring[(s + 1) % RING_SIDES], last.pos),
                hint,
                col,
            );
        }
    }
    rings.first().copied()
}

/// Closes the mouth of `plan`: the wall ring from the `rim` of the hole in the ground down to the
/// throat, and the ramp, walls and brow from the throat to `first`, the first ring of the tunnel.
/// Every edge of the wall is shared with the ground at the rim, with the wall itself or with the
/// tunnel at the throat, so nothing under the ground shows through the mouth.
fn close_mouth(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim, first: &Ring) {
    if rim.edges.is_empty() {
        return;
    }
    let lip = throat(rim, plan.forward(), plan.hole());
    let over = Vec3::Y * (plan.entry_y + FUNNEL);
    for [a, b, c] in wall(rim, &lip, plan.forward()) {
        let middle = (a + b + c) / 3.0;
        let col = rock_color(plan.kind, middle, plan.seed, 0.2);
        push_tri(buf, (a, b, c), over - middle, col);
    }
    skin(buf, (&lip, first), None, (plan.kind, plan.seed));
}

/// Builds ONE merged cave shell mesh (with inward normals and vertex colours) and its trimesh
/// collider, joined to the ground along `rim`, the rim of the hole its mouth cuts.
pub fn build_cave_shell(plan: &CavePlan, rim: &Rim) -> (Mesh, Collider) {
    let mut buf = ShellBuf::default();
    let first = extrude_spine(&mut buf, &plan.main_spine, plan.kind, plan.seed);
    for (idx, alcove) in plan.alcoves.iter().enumerate() {
        extrude_spine(
            &mut buf,
            &alcove.spine,
            plan.kind,
            child(plan.seed, 0xA00 + idx as u64),
        );
    }
    if let Some(first) = first {
        close_mouth(&mut buf, plan, rim, &first);
    }
    add_details(&mut buf, plan, rim);
    let count = buf.positions.len() as u32;
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    let collider = Collider::trimesh_with_config(
        buf.col_verts,
        buf.col_tris,
        TrimeshFlags::FIX_INTERNAL_EDGES,
    );
    (mesh, collider)
}
