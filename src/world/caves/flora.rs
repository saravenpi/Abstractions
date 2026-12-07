//! The flora of a cave. The living flora, the roots hanging from its roof and its giant fungi, is drawn
//! smooth in the flesh material, see `caves/flesh.rs`: the roots in one mesh, see [`clump`], each cluster
//! of fungi on its own, see [`shroom`]. The crystal spires and the glowing tide pool of a sea cave are one
//! merged faceted mesh in [`super::props::glow_material`], each face showing its own share of the glow,
//! see [`shade`]. Its lights are in [`super::lights`].

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::kind::CaveKind;
use super::node::{ramp_u, shade};
use super::plan::{CaveBiome, CavePlan};
use clump::hanging_mesh;
use feet::crystal_foot;
use grow::{Growth, growths};
use shroom::Fungus;

mod cap;
mod clump;
mod feet;
pub(super) mod grow;
mod lathe;
mod profile;
pub(super) mod rest;
pub mod shroom;
mod skin;
pub mod solid;
mod stem;
mod strand;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_living;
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

/// Draws `growth` into `buf` in the colours `c1` and `c2`: a crystal; the living flora is drawn apart.
fn draw(buf: &mut FloraBuf, growth: &Growth, (c1, c2): ([f32; 4], [f32; 4])) {
    let pick = |second: bool| if second { c2 } else { c1 };
    match *growth {
        Growth::Crystal {
            base,
            axis,
            size,
            second,
        } => add_crystal(buf, (base, axis), size, pick(second)),
        Growth::Fungus { .. } | Growth::Vine { .. } => {}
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

/// The flora of one cave, built.
pub struct Flora {
    /// The roots hanging from its roof, drawn in the flesh material.
    pub hanging: Mesh,
    /// Its crystal spires and tide pool, merged.
    pub crystals: Mesh,
    /// The glow of its flora.
    pub glow: LinearRgba,
    /// Its clusters of giant fungi, each on its own so the robot can pick it.
    pub fungi: Vec<Fungus>,
}

/// Builds the flora of `plan`, its crystals in `accent`: the hanging roots with glow-worms in the
/// bioluminescent grotto, the merged crystals and pool, their glow, and the giant fungi.
pub fn build_flora(plan: &CavePlan, accent: [f32; 3]) -> Flora {
    let (c1, c2, glow) = palette(plan, accent);
    let mut buf = FloraBuf::default();
    let grown = growths(plan);
    for growth in &grown {
        draw(&mut buf, growth, (c1, c2));
    }
    add_pool(&mut buf, plan, c1);
    let count = buf.positions.len() as u32;
    let crystals = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, buf.uvs)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    let tones = [[c1[0], c1[1], c1[2]], [c2[0], c2[1], c2[2]]];
    let glowing = plan.biome == CaveBiome::BioluminescentGrotto;
    Flora {
        hanging: hanging_mesh(&grown, tones, glowing),
        crystals,
        glow,
        fungi: fungi(&grown, c1),
    }
}
