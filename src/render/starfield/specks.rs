//! Specks of light on the sky: the nearby stars, and the one mesh that draws them. The galaxies
//! are not specks: `galaxy_light` bakes their light into a map of the whole sky.

use bevy::asset::RenderAssetUsages;
use bevy::math::DVec3;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::tune::{
    CORE_RADIUS, GAIN_CEIL, GAIN_FLOOR, HALO_GAIN, HALO_MOST, STAR_FAINT, STAR_SPAN, SUN_SLOPE,
    SUN_TOP,
};
use crate::render::sky::linear;
use crate::render::smoothstep;
use crate::universe::{LY, StarSpec, system_reach};

/// Light that arrives from a star, as the star field counts it, from which the star shows
/// through the daylight of a sky, fully one step of ten above it: the star of the system the
/// camera is in, which is the sun of that sky, and no other. `starfield.wesl` has the same.
pub const DAY_FLUX: f32 = 1.0;

/// One point of light on the sky shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speck {
    /// Unit vector toward it, in galaxy axes.
    pub dir: Vec3,
    /// Angular radius in radians of the halo, which is the core and its scatter.
    pub size: f32,
    /// Linear colour times brightness.
    pub color: Vec3,
    /// How fast it fades from its centre: low for a crisp star.
    pub soft: f32,
}

/// Returns the distance in light-years of a star seen from `from`, both in metres from the
/// galaxy centre, and the light that arrives from it: the base 10 logarithm of its light output
/// over the squared distance.
pub fn star_light(star: &StarSpec, from: DVec3) -> (f64, f32) {
    let distance = ((star.pos - from).length() / LY).max(1e-4);
    let flux = (star.luminosity / (distance * distance)).max(1e-9).log10() as f32;
    (distance, flux)
}

/// Returns the distance and the light of the star of the system the camera is in, seen from `from`.
///
/// It is [`star_light`] until the camera is half way out to the reach of the system. Inside, the
/// star is the sun of the sky and shines through the day as fully as a star ever does, fading to
/// its plain light at the edge of the system, so it never pops out of the day sky.
pub fn own_light(star: &StarSpec, from: DVec3) -> (f64, f32) {
    let (range, flux) = star_light(star, from);
    let out = smoothstep(
        0.5,
        1.0,
        ((star.pos - from).length() / system_reach(star)) as f32,
    );
    (range, flux + (DAY_FLUX + 1.0 - flux).max(0.0) * (1.0 - out))
}

/// Returns the angular radius in radians of the halo of a star and the gain it is drawn with when
/// the light `flux` arrives from it, the base 10 logarithm of its light. The gain is linear in
/// `flux`: it rises by the same step for each decade of light, from [`GAIN_FLOOR`] at
/// [`STAR_FAINT`] to [`GAIN_CEIL`] at [`STAR_SPAN`] decades above it, and it holds outside that
/// span. The halo grows as the root of the light, the reach of a scatter that falls as the inverse
/// square. `starfield.wesl` repeats this rule, so a star keeps the right size while the camera
/// closes on it.
pub fn shine(flux: f32) -> (f32, f32) {
    let light = 10f32.powf(flux);
    let spread = (1.0 + HALO_GAIN * light.sqrt()).min(HALO_MOST);
    let gain = GAIN_FLOOR + (GAIN_CEIL - GAIN_FLOOR) * (flux - STAR_FAINT) / STAR_SPAN;
    (CORE_RADIUS * spread, gain.clamp(GAIN_FLOOR, GAIN_CEIL))
}

/// Returns how much more than the gain of [`shine`] a star of light `flux` gets: one up to
/// [`SUN_TOP`], and past it the gain grows as the [`SUN_SLOPE`] power of the light, so the sun of
/// the sky keeps its brightness out to the edge of its system. `starfield.wesl` has the same rule.
pub fn excess(flux: f32) -> f32 {
    10f32.powf(SUN_SLOPE * (flux - SUN_TOP).max(0.0))
}

/// Returns the speck of a star seen from `from`, both in metres from the galaxy centre.
///
/// The light that arrives sets both the size and the strength, and the class gives the colour.
pub fn star_speck(star: &StarSpec, from: DVec3) -> Speck {
    speck(star, from, star_light(star, from).1)
}

/// Returns the speck of the star of the system the camera is in, seen from `from`, drawn with
/// the light [`own_light`] gives it.
pub fn own_speck(star: &StarSpec, from: DVec3) -> Speck {
    speck(star, from, own_light(star, from).1)
}

/// Returns the speck of a star seen from `from` when the light `flux` arrives from it. The colour
/// of a star is sRGB, so it is decoded to linear light before the gain scales it.
fn speck(star: &StarSpec, from: DVec3, flux: f32) -> Speck {
    let (size, gain) = shine(flux);
    Speck {
        dir: (star.pos - from).normalize_or(DVec3::Y).as_vec3(),
        size,
        color: linear(star.color).truncate() * gain * excess(flux),
        soft: 0.6,
    }
}

/// Builds the mesh of the specks on a unit shell: one quad each, facing the centre, with the
/// colour in the vertex colours and the softness in their alpha.
pub fn mesh(specks: &[Speck]) -> Mesh {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut positions = Vec::with_capacity(specks.len() * 4);
    let mut normals = Vec::with_capacity(specks.len() * 4);
    let mut uvs = Vec::with_capacity(specks.len() * 4);
    let mut colors = Vec::with_capacity(specks.len() * 4);
    let mut indices = Vec::with_capacity(specks.len() * 6);
    for (i, speck) in specks.iter().enumerate() {
        let side = speck.dir.any_orthonormal_vector();
        let rise = speck.dir.cross(side);
        for (x, y) in corners {
            positions.push((speck.dir + (side * x + rise * y) * speck.size).to_array());
            normals.push((-speck.dir).to_array());
            uvs.push([0.5 + 0.5 * x, 0.5 + 0.5 * y]);
            colors.push(speck.color.extend(speck.soft).to_array());
        }
        let first = (i * 4) as u32;
        indices.extend([first, first + 2, first + 1, first, first + 3, first + 2]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
