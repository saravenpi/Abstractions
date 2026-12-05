//! Merged emissive bioluminescent cave flora: hanging leaf vines, ceiling moss, fungal caps, crystal
//! spires and the glowing tide pool of a sea cave. Its lights are in [`super::lights`], its material
//! is [`super::props::glow_material`]. Each face shows its own share of the glow, see [`shade`].

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::kind::CaveKind;
use super::node::{ramp_u, shade};
use super::plan::{CaveBiome, CavePlan, SpineNode};
use super::ring::Grain;
use super::stand::{Perch, perch};
use super::station::stations;
use super::tune::FUNGUS_SINK;
use crate::universe::hash::{Rng, child};

/// Triangle soup builder for one merged bioluminescent flora and crystal mesh.
#[derive(Default)]
struct FloraBuf {
    /// Vertex positions in cave tangent frame.
    positions: Vec<[f32; 3]>,
    /// Flat normals.
    normals: Vec<[f32; 3]>,
    /// Linear RGBA vertex colours.
    colors: Vec<[f32; 4]>,
    /// Places on the grey ramp, one per face.
    uvs: Vec<[f32; 2]>,
}

/// Emits one flat-shaded triangle into `buf`.
fn push_tri(buf: &mut FloraBuf, a: Vec3, b: Vec3, c: Vec3, col: [f32; 4]) {
    let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
    buf.positions
        .extend([a.to_array(), b.to_array(), c.to_array()]);
    buf.normals.extend([n.to_array(); 3]);
    buf.colors.extend([col; 3]);
    buf.uvs.extend([[ramp_u(shade(n)), 0.5]; 3]);
}

/// Adds a hanging bioluminescent leaf vine draped downward from `top` for `len` metres.
fn add_vine(buf: &mut FloraBuf, top: Vec3, len: f32, col: [f32; 4], seed: u64) {
    let mut rng = Rng::new(seed);
    let leaves = ((len * 2.2) as usize).clamp(3, 8);
    let step = len / leaves as f32;
    for k in 0..leaves {
        let sway = Vec3::new(
            (k as f32 * 1.1 + seed as f32).sin() * 0.14,
            -(k as f32 * step),
            (k as f32 * 0.9).cos() * 0.14,
        );
        let p = top + sway;
        let ang = rng.unit() as f32 * TAU;
        let side = Vec3::new(ang.cos(), 0.0, ang.sin()) * (0.22 + rng.unit() as f32 * 0.16);
        let tip = p - Vec3::Y * (step * 1.15);
        push_tri(buf, p, p + side, tip, col);
        push_tri(buf, p, tip, p - side, col);
    }
}

/// Adds a pointed 5-sided glowing crystal spire growing from `base` along `dir`.
fn add_crystal(
    buf: &mut FloraBuf,
    base: Vec3,
    dir: Vec3,
    (radius, len): (f32, f32),
    col: [f32; 4],
) {
    let axis = dir.normalize_or(Vec3::Y);
    let right = axis.any_orthonormal_vector();
    let fwd = axis.cross(right);
    let tip = base + axis * len;
    let ring: [Vec3; 5] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 5.0;
        base + (right * a.cos() + fwd * a.sin()) * radius
    });
    for k in 0..5 {
        push_tri(buf, ring[k], ring[(k + 1) % 5], tip, col);
    }
}

/// Adds a giant glowing fungal cap with a tapered stem at `base`.
fn add_fungus(
    buf: &mut FloraBuf,
    base: Vec3,
    (height, cap_r): (f32, f32),
    (stem_col, cap_col): ([f32; 4], [f32; 4]),
) {
    let top = base + Vec3::Y * height;
    let peak = top + Vec3::Y * (cap_r * 0.48);
    let ring: [Vec3; 6] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 6.0;
        Vec3::new(a.cos(), 0.0, a.sin())
    });
    for k in 0..6 {
        let (d0, d1) = (ring[k], ring[(k + 1) % 6]);
        push_tri(
            buf,
            base + d0 * (cap_r * 0.22),
            base + d1 * (cap_r * 0.22),
            top,
            stem_col,
        );
        push_tri(buf, top + d0 * cap_r, top + d1 * cap_r, peak, cap_col);
        push_tri(
            buf,
            top + d1 * cap_r,
            top + d0 * cap_r,
            top - Vec3::Y * 0.08,
            stem_col,
        );
    }
}

/// Populates biome-specific glowing foliage at one spine node: vines under its roof, and crystals or
/// fungal caps grown out of the wall at `stand`, none where it has no place to stand.
fn add_node_flora(
    buf: &mut FloraBuf,
    biome: CaveBiome,
    (node, stand, i, seed): (SpineNode, Option<Perch>, usize, u64),
    (c1, c2): ([f32; 4], [f32; 4]),
) {
    let mut rng = Rng::new(child(seed, 0x1000 + i as u64));
    match biome {
        CaveBiome::BioluminescentGrotto => {
            let off = Vec3::new(
                (rng.unit() as f32 - 0.5) * node.rx * 0.9,
                node.ry * 0.86,
                (rng.unit() as f32 - 0.5) * node.rx * 0.9,
            );
            add_vine(
                buf,
                node.pos + off,
                1.4 + rng.unit() as f32 * 2.0,
                if i % 2 == 0 { c1 } else { c2 },
                child(seed, 0x2000 + i as u64),
            );
        }
        CaveBiome::CrystalSpire => {
            let Some(stand) = stand else { return };
            let dir = stand.grow(0.35, (rng.unit() as f32 - 0.5) * 0.4);
            let radius = 0.28 + rng.unit() as f32 * 0.24;
            let len = 1.5 + rng.unit() as f32 * 2.1;
            let col = if i % 3 == 0 { c2 } else { c1 };
            add_crystal(buf, stand.sunk(radius), dir, (radius, len), col);
        }
        CaveBiome::MycelialDepths => {
            let Some(stand) = stand else { return };
            add_fungus(
                buf,
                stand.sunk(FUNGUS_SINK),
                (
                    0.9 + rng.unit() as f32 * 1.3,
                    0.55 + rng.unit() as f32 * 0.75,
                ),
                (c2, c1),
            );
        }
    }
}

/// Adds the glowing tide pool of a sea cave on the floor of its chamber, as plankton glows in sea caves:
/// a disc laid on the slope of the floor a hand over it, its rim sinking under the rising sides of the
/// trough. Other kinds have none.
fn add_pool(buf: &mut FloraBuf, plan: &CavePlan, col: [f32; 4]) {
    let spine = &plan.main_spine;
    if plan.kind != CaveKind::Sea || spine.len() < 3 {
        return;
    }
    let k = (spine.len() - 3).max(1);
    let (a, b) = (spine[k.saturating_sub(1)].pos, spine[k + 1].pos);
    let run = Vec2::new(b.x - a.x, b.z - a.z);
    let grade = run.normalize_or_zero() * ((b.y - a.y) / run.length().max(1.0));
    let centre = plan.chamber_center.with_y(plan.chamber_floor_y + 0.05);
    let radius = plan.chamber_radius * 0.4;
    let at = |turn: f32| {
        let d = Vec2::from_angle(turn) * radius;
        centre + Vec3::new(d.x, grade.dot(d), d.y)
    };
    for s in 0..16 {
        let (p, q) = (at(TAU * s as f32 / 16.0), at(TAU * (s + 1) as f32 / 16.0));
        push_tri(buf, centre, q, p, col);
    }
}

/// Returns the two vertex colours and the glow of the flora of `plan`, `accent` being the colour of
/// the deep vein its crystals take.
fn palette(plan: &CavePlan, accent: [f32; 3]) -> ([f32; 4], [f32; 4], LinearRgba) {
    match plan.biome {
        CaveBiome::BioluminescentGrotto => (
            LinearRgba::from(Color::srgb(0.18, 0.92, 0.78)).to_f32_array(),
            LinearRgba::from(Color::srgb(0.32, 0.98, 0.56)).to_f32_array(),
            LinearRgba::rgb(0.35, 1.45, 1.15),
        ),
        CaveBiome::CrystalSpire => (
            LinearRgba::from(Color::srgb(accent[0], accent[1], accent[2])).to_f32_array(),
            LinearRgba::from(Color::srgb(0.74, 0.86, 1.0)).to_f32_array(),
            LinearRgba::rgb(accent[0], accent[1], accent[2] * 1.1),
        ),
        CaveBiome::MycelialDepths => (
            LinearRgba::from(Color::srgb(0.95, 0.66, 0.24)).to_f32_array(),
            LinearRgba::from(Color::srgb(0.24, 0.84, 0.76)).to_f32_array(),
            LinearRgba::rgb(1.35, 0.92, 0.38),
        ),
    }
}

/// Builds ONE merged emissive bioluminescent foliage and crystal mesh for `plan`, and its glow.
pub fn build_flora_mesh(plan: &CavePlan, accent: [f32; 3]) -> (Mesh, LinearRgba) {
    let (c1, c2, emissive) = palette(plan, accent);
    let mut buf = FloraBuf::default();
    let (first, across) = (plan.main_spine[0], plan.forward().perp());
    for k in 0..8 {
        let side = (k as f32 - 3.5) / 3.5 * 0.8;
        let reach = side * first.rx;
        let lip = first.pos
            + Vec3::new(across.x * reach, 0.0, across.y * reach)
            + Vec3::Y * (first.ry * (1.0 - side * side).sqrt());
        let seed = child(plan.seed, 0xE00 + k as u64);
        add_vine(&mut buf, lip, 1.4 + (k % 3) as f32 * 0.4, c1, seed);
    }
    let (stations, grain) = (stations(&plan.main_spine), Grain::new(plan.kind, plan.seed));
    for (i, &node) in plan.main_spine.iter().enumerate().skip(2) {
        let stand = perch(plan, (&stations, &grain), i, i % 2 == 0);
        add_node_flora(&mut buf, plan.biome, (node, stand, i, plan.seed), (c1, c2));
    }
    add_pool(&mut buf, plan, c1);
    let count = buf.positions.len() as u32;
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, buf.uvs)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    (mesh, emissive)
}
