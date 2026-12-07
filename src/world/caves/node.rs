//! The mesh of a mineral node: crystals of the habit of its mineral on a lump of host rock, see
//! [`cluster`], flat-shaded in vertex colours and marked for the stone surface of
//! [`crate::world::ground::NodeMaterial`]. Each face also carries how much of the glow of the node it shows,
//! as a place on the grey ramp of [`ramp`], so a glowing crystal keeps its facets: the glow of the standard
//! material is one colour for a whole mesh unless a texture scales it.
//!
//! Each mineral has [`VARIANTS`] shapes, whole and broken, each built once with its collider and shared by
//! every node that shows it, so the nodes of one shape draw as instances of one mesh.

use std::sync::OnceLock;

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::world::colormap;
use crate::world::propmesh::{VARIANTS, cluster};
use crate::world::rocks::Mineral;

mod form;
#[cfg(test)]
mod tests_hull;

pub(crate) use form::{node_foot, variant, whole};

/// The way the glow of a node falls in its own frame, a unit vector: from one side and a little
/// above, so the faces of a crystal differ and those turned to the wall are the darkest.
const KEY: Vec3 = Vec3::new(0.8, 0.48, 0.36);

/// Share of its glow the face turned furthest from [`KEY`] still shows. Unit: none.
const DIM: f32 = 0.15;

/// Texels of the grey ramp, from black to white.
const RAMP_STEPS: u32 = 256;

/// Shapes of the nodes: every mineral, every variant, broken and whole.
const SHAPES: usize = Mineral::ALL.len() * VARIANTS * 2;

/// Returns the share of the glow of its node a face of unit `normal` shows, from [`DIM`] to 1.
pub fn shade(normal: Vec3) -> f32 {
    let lit = 0.5 + 0.5 * normal.dot(KEY);
    DIM + (1.0 - DIM) * lit * lit
}

/// Returns the place along the grey ramp whose texel holds `shade`, the middle of that texel, so
/// nearest and linear sampling both read it.
pub fn ramp_u(shade: f32) -> f32 {
    (0.5 + shade.clamp(0.0, 1.0) * (RAMP_STEPS - 1) as f32) / RAMP_STEPS as f32
}

/// Returns the grey ramp the glow of a node is scaled by: one row of texels from black to white, in
/// linear values.
pub fn ramp() -> Image {
    let size = Extent3d {
        width: RAMP_STEPS,
        height: 1,
        depth_or_array_layers: 1,
    };
    let grey = |step: u32| [step as u8, step as u8, step as u8, 255];
    Image::new(
        size,
        TextureDimension::D2,
        (0..RAMP_STEPS).flat_map(grey).collect(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

/// One shape of a node: its mesh and the collider that holds it.
struct Shape {
    /// The mesh, growing up its Y axis.
    mesh: Mesh,
    /// The convex hull of every corner of the mesh, so the robot stops at the tips of the crystals and the
    /// aim ray meets the node itself; a ball where the mesh has no hull.
    hull: Collider,
}

/// Gives every corner of `mesh` the colour its lookup names, and its place on the grey ramp from its slope.
fn glaze(mesh: &mut Mesh) {
    let (
        Some(VertexAttributeValues::Float32x2(uvs)),
        Some(VertexAttributeValues::Float32x3(normals)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
    )
    else {
        unreachable!("a cluster carries its colour lookups and normals")
    };
    let colours: Vec<[f32; 4]> = uvs
        .iter()
        .map(|uv| colormap::colour(*uv))
        .map(|[r, g, b]| [r, g, b, 1.0])
        .collect();
    let places: Vec<[f32; 2]> = normals
        .iter()
        .map(|n| [ramp_u(shade(Vec3::from(*n))), 0.5])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, places);
}

/// Builds variant `variant` of the node of `mineral`, whole or broken, glazed, with the hull of its corners.
fn build(mineral: Mineral, variant: usize, whole: bool) -> Shape {
    let mut mesh = cluster(mineral, variant, whole).into_mesh();
    glaze(&mut mesh);
    let points: Vec<Vec3> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(corners)) => {
            corners.iter().map(|c| Vec3::from(*c)).collect()
        }
        _ => Vec::new(),
    };
    let ball = || {
        Collider::compound(vec![(
            Vec3::Y * 0.5,
            Quat::IDENTITY,
            Collider::sphere(0.55),
        )])
    };
    let hull = Collider::convex_hull(&points).unwrap_or_else(ball);
    Shape { mesh, hull }
}

/// Returns the shape of variant `variant` of the node of `mineral`, whole or broken, built the first time
/// it is asked for.
fn shape(mineral: Mineral, variant: usize, whole: bool) -> &'static Shape {
    static BUILT: [OnceLock<Shape>; SHAPES] = [const { OnceLock::new() }; SHAPES];
    let slot = (mineral as usize * VARIANTS + variant % VARIANTS) * 2 + usize::from(whole);
    BUILT[slot].get_or_init(|| build(mineral, variant, whole))
}

/// Returns the mesh of variant `variant` of the node of `mineral`, whole or broken, growing up its Y axis.
pub(crate) fn node_mesh(mineral: Mineral, variant: usize, whole: bool) -> Mesh {
    shape(mineral, variant, whole).mesh.clone()
}

/// Returns the collider of variant `variant` of the node of `mineral`, whole or broken: the hull of its
/// mesh, which holds every corner of it.
pub(crate) fn node_hull(mineral: Mineral, variant: usize, whole: bool) -> Collider {
    shape(mineral, variant, whole).hull.clone()
}
