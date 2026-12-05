//! Darkening dug terrain facets via the palette lookup coordinates in `ATTRIBUTE_UV_0`, and showing the
//! vein a crater lays bare.

use bevy::math::DVec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::DigStamp;
use super::map::{CHUNK_CULL_MARGIN, sample_stamps};
use super::tune::{BEDROCK_VALUE, BEDROCK_WARM};
use crate::universe::BodyId;
use crate::world::colormap;
use crate::world::mesh::Frame;
use crate::world::rocks::Vein;
use crate::world::shapes::srgb;

/// Exposed subsoil sRGB tint blended into dug crater facets.
const SOIL_TINT: [f32; 3] = [0.24, 0.19, 0.14];

/// Blends an encoded colormap `[u, v]` texel toward [`SOIL_TINT`] by `mix` (`0.0..=1.0`).
fn blend_uv(uv: [f32; 2], mix: f32) -> [f32; 2] {
    let bx_r = (uv[0] * 1024.0).floor().clamp(0.0, 1023.0) as u32;
    let r = (bx_r % 32) as f32 / 31.0;
    let g = (uv[1] * 32.0).floor().clamp(0.0, 31.0) / 31.0;
    let b = (bx_r / 32) as f32 / 31.0;
    let nr = r * (1.0 - mix) + SOIL_TINT[0] * mix;
    let ng = g * (1.0 - mix) + SOIL_TINT[1] * mix;
    let nb = b * (1.0 - mix) + SOIL_TINT[2] * mix;
    colormap::uv(srgb(nr, ng, nb))
}

/// Evaluates dig depth at each mesh vertex for stamps overlapping `frame`.
pub(super) fn vertex_depths(
    stamps: &[DigStamp],
    mesh: &Mesh,
    planet: BodyId,
    frame: &Frame,
    globe_radius: f64,
) -> Option<Vec<f32>> {
    let origin_dir = frame.origin.normalize_or(DVec3::Y);
    let active: Vec<&DigStamp> = stamps
        .iter()
        .filter(|s| {
            let sd = DVec3::from_array(s.dir).normalize_or(DVec3::Y);
            s.planet == planet
                && origin_dir.distance(sd) * globe_radius
                    <= CHUNK_CULL_MARGIN + f64::from(s.radius.max(0.0))
        })
        .collect();
    if active.is_empty() {
        return None;
    }
    let VertexAttributeValues::Float32x3(pos) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
        return None;
    };
    Some(
        pos.iter()
            .map(|p| {
                let world = frame.origin + frame.rot * Vec3::from_array(*p).as_dvec3();
                sample_stamps(
                    active.iter().copied(),
                    world.normalize_or(DVec3::Y),
                    globe_radius,
                )
            })
            .collect(),
    )
}

/// Returns colour lookup `uv` of a facet whose deepest corner a crater dug `peak` metres, tinted toward
/// exposed soil as a dug chunk facet is: unchanged when the facet is barely dug.
fn tinted(uv: [f32; 2], peak: f32) -> [f32; 2] {
    if peak <= 0.04 {
        return uv;
    }
    blend_uv(uv, (peak / 1.6).clamp(0.22, 0.65))
}

/// Returns the sRGB colour of the rock a dig lays bare under ground whose open rock is sRGB `rock`: a warm
/// dark grey of about its value. On the ground only water is teal, so bared rock in a pit, a tunnel wall
/// or a level cut is grey-brown on every world, whatever the hue of its open rock.
pub fn bedrock(rock: (f32, f32, f32)) -> (f32, f32, f32) {
    let value = ((rock.0 + rock.1 + rock.2) / 3.0).clamp(BEDROCK_VALUE.0, BEDROCK_VALUE.1);
    let [r, g, b] = BEDROCK_WARM.map(|warm| value * warm);
    (r, g, b)
}

/// Returns the colour lookup of ground of linear colour `from` that a vein crosses: `share` of the
/// linear colour `tone` of its mineral mixed into it. The one mix of a vein into dug ground, for a
/// crater floor and a tunnel wall alike.
pub fn veined(from: [f32; 3], tone: [f32; 3], share: f32) -> [f32; 2] {
    let mixed = |i: usize| from[i] + (tone[i] - from[i]) * share;
    colormap::uv([mixed(0), mixed(1), mixed(2), 1.0])
}

/// Returns the colour lookup of a triangle of ground of lookup `uv` whose deepest corner a crater dug
/// `peak` metres: the soil shade of [`tinted`], and over it the tint of the vein of `vein` the crater
/// lays bare at `middle`, the planet position of the middle of the dug triangle, where a seam is open
/// `peak` metres down. `middle` is read only for a dug triangle, and the vein field once.
pub fn crater(uv: [f32; 2], peak: f32, vein: &Vein, middle: impl FnOnce() -> DVec3) -> [f32; 2] {
    if peak <= 0.04 {
        return uv;
    }
    let shade = tinted(uv, peak);
    match vein.tint(middle(), peak) {
        Some((mineral, share)) => veined(colormap::colour(shade), mineral.linear(), share),
        None => shade,
    }
}

/// Updates facet UVs on `mesh`, drawn in `frame`, wherever `depths` indicate freshly dug craters, with
/// the vein of `vein` each one lays bare.
pub(super) fn apply_uv_tint(mesh: &mut Mesh, depths: &[f32], (frame, vein): (&Frame, &Vein)) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let middles: Vec<Vec3> = at
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| (Vec3::from(tri[0]) + Vec3::from(tri[1]) + Vec3::from(tri[2])) / 3.0)
        .collect();
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    else {
        return;
    };
    for (tri_idx, tri) in uvs.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let base = tri_idx * 3;
        let peak = depths[base].max(depths[base + 1]).max(depths[base + 2]);
        let middle = || frame.origin + frame.rot * middles[tri_idx].as_dvec3();
        let shade = crater(tri[0], peak, vein, middle);
        tri.fill(shade);
    }
}
