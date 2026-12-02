//! The shared cave materials, and the crystal clusters and colours of the deep minerals of caves.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::ActiveCaves;
use super::plan::CavePlan;
use crate::universe::hash::Rng;
use crate::world::Globe;
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, mined_vein};

/// Returns a distinct sRGB colour for `mineral` so cave crystal veins read clearly underground.
pub fn mineral_rgb(mineral: Mineral) -> [f32; 3] {
    match mineral {
        Mineral::Amethyst => [0.68, 0.34, 0.96],
        Mineral::Corundum => [0.94, 0.18, 0.34],
        Mineral::Cryolite => [0.66, 0.92, 0.98],
        Mineral::Cobaltite => [0.22, 0.44, 0.95],
        Mineral::Wolframite => [0.42, 0.46, 0.54],
        Mineral::Chromite => [0.56, 0.62, 0.66],
        Mineral::Osmium => [0.62, 0.74, 0.88],
        Mineral::Moissanite => [0.22, 0.92, 0.72],
        Mineral::Lonsdaleite => [0.98, 0.84, 0.32],
        Mineral::Ilmenite => [0.34, 0.32, 0.40],
        Mineral::Cinnabar => [0.92, 0.24, 0.18],
        Mineral::Copper => [0.88, 0.46, 0.24],
        Mineral::Pyrite => [0.86, 0.76, 0.32],
        Mineral::Malachite => [0.20, 0.78, 0.46],
        Mineral::Jade => [0.28, 0.82, 0.54],
        Mineral::Quartz => [0.88, 0.90, 0.94],
        Mineral::Brimstone => [0.95, 0.88, 0.22],
        _ => [0.52, 0.56, 0.62],
    }
}

/// Returns shared cave rock and mineral materials, initializing them once.
pub(super) fn shared_materials(
    active: &mut ActiveCaves,
    materials: &mut Assets<StandardMaterial>,
) -> (Handle<StandardMaterial>, Handle<StandardMaterial>) {
    let shell = active
        .shell_mat
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.92,
                ..default()
            })
        })
        .clone();
    let mineral = active
        .mineral_mat
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::rgb(0.18, 0.22, 0.26),
                perceptual_roughness: 0.35,
                metallic: 0.25,
                ..default()
            })
        })
        .clone();
    (shell, mineral)
}

/// Mutable vertex attribute buffers for procedural crystal node meshes.
type RawBufs<'a> = (
    &'a mut Vec<[f32; 3]>,
    &'a mut Vec<[f32; 3]>,
    &'a mut Vec<[f32; 4]>,
);

/// Appends one pointed 5-sided crystal spire to raw mesh buffers.
fn push_spire(
    (pos, norm, col): RawBufs<'_>,
    (ang, tilt, h, r): (f32, f32, f32, f32),
    rgba: [f32; 4],
) {
    let tip = Vec3::new(ang.cos() * tilt * h, h, ang.sin() * tilt * h);
    let ring: [Vec3; 5] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 5.0;
        Vec3::new(
            a.cos() * r + ang.cos() * 0.18,
            0.0,
            a.sin() * r + ang.sin() * 0.18,
        )
    });
    for k in 0..5 {
        let (a, b) = (ring[k], ring[(k + 1) % 5]);
        let n = (b - a).cross(tip - a).normalize_or(Vec3::Y).to_array();
        pos.extend([a.to_array(), b.to_array(), tip.to_array()]);
        norm.extend([n; 3]);
        col.extend([rgba; 3]);
    }
}

/// Builds a faceted 3-spire crystal/ore cluster mesh for `mineral`.
pub(super) fn build_node_mesh(mineral: Mineral, seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let rgb = mineral_rgb(mineral);
    let (mut pos, mut norm, mut col) = (Vec::new(), Vec::new(), Vec::new());
    for spire in 0..3 {
        let ang = TAU * spire as f32 / 3.0 + rng.unit() as f32 * 0.5;
        let params = if spire == 0 {
            (ang, 0.08, 1.15, 0.42)
        } else {
            (ang, 0.38, 0.72 + rng.unit() as f32 * 0.32, 0.28)
        };
        let s = 0.85 + spire as f32 * 0.08;
        let rgba = LinearRgba::from(Color::srgb(rgb[0] * s, rgb[1] * s, rgb[2] * s)).to_f32_array();
        push_spire((&mut pos, &mut norm, &mut col), params, rgba);
    }
    let count = pos.len() as u32;
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norm)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
    .with_inserted_indices(Indices::U32((0..count).collect()))
}

/// Samples the planet's deep underground vein at the cavern chamber for crystal biome accent colour.
pub fn cave_accent(globe: &Globe, frame: &Frame, plan: &CavePlan) -> [f32; 3] {
    let world = frame.origin + frame.rot * plan.chamber_center.as_dvec3();
    mineral_rgb(mined_vein(globe.record(), globe.seed(), world, 6.5).unwrap_or(Mineral::Amethyst))
}
