//! The shared cave materials, and the crystal clusters and ore lumps of the minerals of caves, in the
//! tones of [`STONE_TONES`]: crystals glow with the material of the cave flora, ores do not.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::ActiveCaves;
use super::plan::CavePlan;
use crate::universe::hash::Rng;
use crate::world::Globe;
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, STONE_TONES, mined_vein};

/// Factor on the tone of a crystal for its glow.
const CRYSTAL_GLOW: f32 = 1.6;

/// Returns true when `mineral` grows in clear crystals that glow in the dark of a cave, false for an
/// ore or a rock that sits in dull lumps.
pub fn crystal(mineral: Mineral) -> bool {
    matches!(
        mineral,
        Mineral::Quartz
            | Mineral::Amethyst
            | Mineral::Cryolite
            | Mineral::Corundum
            | Mineral::Moissanite
            | Mineral::Lonsdaleite
            | Mineral::Cinnabar
            | Mineral::Brimstone
    )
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
                emissive: LinearRgba::rgb(0.05, 0.05, 0.06),
                perceptual_roughness: 0.35,
                metallic: 0.45,
                ..default()
            })
        })
        .clone();
    (shell, mineral)
}

/// Returns the material of a node of `mineral`: one glowing material per crystal, made once, or the
/// shared mineral material for an ore.
pub(super) fn node_material(
    active: &mut ActiveCaves,
    materials: &mut Assets<StandardMaterial>,
    mineral: Mineral,
) -> Handle<StandardMaterial> {
    if !crystal(mineral) {
        return shared_materials(active, materials).1;
    }
    let [r, g, b] = STONE_TONES[mineral as usize].map(|c| c * CRYSTAL_GLOW);
    let glow = LinearRgba::rgb(r, g, b);
    let made = active.glows.entry(mineral);
    made.or_insert_with(|| materials.add(glow_material(glow)))
        .clone()
}

/// Returns the material of cave flora and crystals glowing `emissive`: two-sided, so a leaf shows from
/// both faces. Every one shares one pipeline, which the warm-up compiles.
pub fn glow_material(emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        emissive,
        perceptual_roughness: 0.45,
        cull_mode: None,
        ..default()
    }
}

/// Mutable vertex attribute buffers for procedural crystal node meshes.
type RawBufs<'a> = (
    &'a mut Vec<[f32; 3]>,
    &'a mut Vec<[f32; 3]>,
    &'a mut Vec<[f32; 4]>,
);

/// Appends one pointed 5-sided spire to raw mesh buffers, leaning `tilt` toward `ang`, `h` tall and
/// `r` wide at its base.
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

/// Returns the flat-shaded triangle list of positions `pos`, normals `norm` and colours `col`.
fn flat_mesh(pos: Vec<[f32; 3]>, norm: Vec<[f32; 3]>, col: Vec<[f32; 4]>) -> Mesh {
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

/// Builds the node mesh of `mineral`, growing up its Y axis: a cluster of five tall crystal spires, or
/// five squat lumps of ore spread wide.
pub(super) fn build_node_mesh(mineral: Mineral, seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let tone = STONE_TONES[mineral as usize];
    let (tall, wide, lean) = if crystal(mineral) {
        (1.0, 1.0, 0.38)
    } else {
        (0.42, 1.45, 0.9)
    };
    let (mut pos, mut norm, mut col) = (Vec::new(), Vec::new(), Vec::new());
    for spire in 0..5 {
        let ang = TAU * spire as f32 / 5.0 + rng.unit() as f32 * 0.6;
        let (h, r) = if spire == 0 {
            (1.2, 0.36)
        } else {
            (0.6 + rng.unit() as f32 * 0.4, 0.24)
        };
        let params = (
            ang,
            if spire == 0 { 0.06 } else { lean },
            h * tall,
            r * wide,
        );
        let s = 0.85 + spire as f32 * 0.06;
        let rgba = [tone[0] * s, tone[1] * s, tone[2] * s, 1.0];
        push_spire((&mut pos, &mut norm, &mut col), params, rgba);
    }
    flat_mesh(pos, norm, col)
}

/// Samples the planet's deep underground vein at the cavern chamber for the accent colour of crystal
/// flora, in sRGB.
pub fn cave_accent(globe: &Globe, frame: &Frame, plan: &CavePlan) -> [f32; 3] {
    let world = frame.origin + frame.rot * plan.chamber_center.as_dvec3();
    let mineral = mined_vein(globe.record(), globe.seed(), world, 6.5).unwrap_or(Mineral::Amethyst);
    let tone = LinearRgba::from_f32_array_no_alpha(STONE_TONES[mineral as usize]);
    Color::from(tone).to_srgba().to_f32_array_no_alpha()
}
