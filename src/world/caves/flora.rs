//! Merged emissive bioluminescent cave flora: hanging leaf vines, ceiling moss, crystal spires and the
//! glowing tide pool of a sea cave; the giant fungi are built on their own, see [`shroom`]. Its lights
//! are in [`super::lights`], its material is [`super::props::glow_material`]. Each face shows its own
//! share of the glow, see [`shade`].

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::kind::CaveKind;
use super::node::{ramp_u, shade};
use super::plan::{CaveBiome, CavePlan};
use crate::universe::hash::Rng;
use feet::crystal_foot;
use grow::{Growth, growths};
use shroom::Fungus;

mod cap;
mod feet;
pub(super) mod grow;
pub(super) mod rest;
pub mod shroom;
pub mod solid;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_shroom;
mod tune;

pub use solid::plugin;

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

/// Adds a pointed 5-sided glowing crystal spire growing from `base` along the unit `axis`.
fn add_crystal(
    buf: &mut FloraBuf,
    (base, axis): (Vec3, Vec3),
    (radius, len): (f32, f32),
    col: [f32; 4],
) {
    let tip = base + axis * len;
    let ring = crystal_foot(base, axis, radius);
    for k in 0..5 {
        push_tri(buf, ring[k], ring[(k + 1) % 5], tip, col);
    }
}

/// Draws `growth` into `buf` in the colours `c1` and `c2`.
fn draw(buf: &mut FloraBuf, growth: &Growth, (c1, c2): ([f32; 4], [f32; 4])) {
    let pick = |second: bool| if second { c2 } else { c1 };
    match *growth {
        Growth::Vine {
            top,
            len,
            seed,
            second,
        } => add_vine(buf, top, len, pick(second), seed),
        Growth::Crystal {
            base,
            axis,
            size,
            second,
        } => add_crystal(buf, (base, axis), size, pick(second)),
        Growth::Fungus { .. } => {}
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

/// Returns the clusters of giant fungi of `grown`, each built on its own in the linear colour `tone`.
fn fungi(grown: &[Growth], tone: [f32; 4]) -> Vec<Fungus> {
    let feet = grown.iter().filter_map(|growth| match *growth {
        Growth::Fungus { base, size } => Some((base, size)),
        _ => None,
    });
    feet.enumerate()
        .map(|(idx, (base, size))| Fungus::grow(idx, base, size, tone))
        .collect()
}

/// Builds ONE merged emissive bioluminescent foliage and crystal mesh for `plan`, its glow, and its giant
/// fungi, each cluster on its own so the robot can pick it.
pub fn build_flora_mesh(plan: &CavePlan, accent: [f32; 3]) -> (Mesh, LinearRgba, Vec<Fungus>) {
    let (c1, c2, emissive) = palette(plan, accent);
    let mut buf = FloraBuf::default();
    let grown = growths(plan);
    for growth in &grown {
        draw(&mut buf, growth, (c1, c2));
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
    (mesh, emissive, fungi(&grown, c1))
}
