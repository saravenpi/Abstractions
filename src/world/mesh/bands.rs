//! The deck of a gas giant: a smooth sphere at the sea level radius, coloured in the bands and
//! storm of its [`Giant`] look so the quadtree deck matches `bodies.wesl` across the hand-over.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::frame::Frame;
use super::patch::Patch;
use super::skirt;
use super::smooth::{SmoothMesh, TERRAIN, Vertex};
use super::span::Span;
use crate::universe::Giant;
use crate::world::Globe;

/// Cells along one side of every deck node: 230 m cells on the deepest nodes of a 150 km giant, which
/// leaves the cells a few centimetres under the sphere.
pub const CELLS: usize = 16;

/// Returns a value in `[0, 1)` from integer hash state `h0`, matching `mixed` in `common.wesl`.
fn mixed(h0: u32) -> f32 {
    let h = (h0 ^ (h0 >> 15)).wrapping_mul(0x2C1B_3C6D);
    let h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    let h = h ^ (h >> 15);
    (h >> 8) as f32 / 16_777_216.0
}

/// Returns a value in `[0, 1)` at lattice point `p`, matching `hash31` in `common.wesl`.
fn hash31(p: Vec3) -> f32 {
    let q = p.as_ivec3().as_uvec3();
    mixed(
        q.x.wrapping_mul(0x27D4_EB2D)
            .wrapping_add(q.y.wrapping_mul(0x1656_67B1))
            .wrapping_add(q.z.wrapping_mul(0x9E37_79B1)),
    )
}

/// Returns smooth 3D value noise in `[0, 1)`, matching `space_noise` in `cloud_field.wesl`.
fn space_noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let c = |dx, dy, dz| hash31(i + Vec3::new(dx, dy, dz));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let low = mix(
        mix(c(0.0, 0.0, 0.0), c(1.0, 0.0, 0.0), u.x),
        mix(c(0.0, 1.0, 0.0), c(1.0, 1.0, 0.0), u.x),
        u.y,
    );
    let high = mix(
        mix(c(0.0, 0.0, 1.0), c(1.0, 0.0, 1.0), u.x),
        mix(c(0.0, 1.0, 1.0), c(1.0, 1.0, 1.0), u.x),
        u.y,
    );
    mix(low, high, u.z)
}

/// Returns 4-octave fractal noise at `p`, matching `fbm_planet` in `bodies.wesl`.
fn fbm_planet(p: Vec3) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    for _ in 0..4 {
        sum += amp * (space_noise(p * freq) - 0.5);
        freq *= 2.07;
        amp *= 0.5;
    }
    sum
}

/// Returns Hermite interpolation of `x` between `edge0` and `edge1`.
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the linear RGB surface colour of `giant` at planet-fixed unit direction `p`, matching
/// `surface` in `bodies.wesl`.
fn giant_color(giant: &Giant, p: Vec3) -> Vec3 {
    let warp = Vec3::new(
        fbm_planet(p * 2.4 + Vec3::new(3.1, 1.7, 5.9)),
        fbm_planet(p * 2.4 + Vec3::new(7.4, 2.3, 1.2)),
        fbm_planet(p * 2.4 + Vec3::new(2.8, 8.6, 4.5)),
    );
    let q = p + warp * 0.28;
    let eddy = fbm_planet(q * Vec3::new(1.8, 6.2, 1.8));
    let wave = (q.y * giant.bands + giant.phase + eddy * 4.2).sin();
    let t = smoothstep(-0.65, 0.65, wave);
    let festoon = smoothstep(0.15, 0.55, eddy.abs());
    let mid = giant.second.lerp(giant.storm, 0.35);
    let zoned = giant.first.lerp(giant.second, t).lerp(mid, festoon * 0.55);
    let polar = smoothstep(0.75, 1.0, p.y.abs());
    let banded = zoned.lerp(giant.second * 0.72, polar * 0.65);
    let rim = p.dot(giant.spot.as_vec3()) + warp.y * 0.012;
    let spot = smoothstep(giant.size, giant.size + (1.0 - giant.size) * 0.45, rim);
    banded.lerp(giant.storm, spot)
}

/// Returns the linear RGBA colour of the deck of `globe` in unit direction `dir`: its [`Giant`]
/// zones, belts, polar darkening and storm spot matching `bodies.wesl`.
pub fn band(globe: &Globe, dir: DVec3) -> [f32; 4] {
    let Some(giant) = Giant::of(globe.record(), globe.seed()) else {
        let look = globe.record().class.look();
        return [look.land.x, look.land.y, look.land.z, 1.0];
    };
    let rgb = giant_color(&giant, dir.normalize().as_vec3());
    [rgb.x, rgb.y, rgb.z, 1.0]
}

/// Adds the deck over `span` to `mesh` in `frame`: one vertex per grid point at height 0, lit as the
/// sphere is and in the band colour of its direction, two triangles per cell, and skirts `skirt` metres
/// deep when that is above 0.
pub fn fill(mesh: &mut SmoothMesh, span: &Span, frame: &Frame, skirt: f32) {
    let n = span.n;
    let flat = vec![vec![0.0; n + 1]; n + 1];
    let patch = Patch::new(span, frame, &flat, f32::NEG_INFINITY);
    let globe = span.terrain.globe();
    let base = mesh.count();
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        let [r, g, b, _] = band(globe, span.dir(i, j));
        mesh.push(Vertex {
            at: patch.at(i, j),
            normal: patch.up(i, j),
            colour: [r, g, b, TERRAIN],
            strata: [0.0; 4],
            turf: None,
            toward: None,
        });
    }
    for corners in patch.triangles_kept(|_, _, _| true) {
        mesh.tri(corners.map(|k| base + k));
    }
    if skirt > 0.0 {
        skirt::add(mesh, &patch, base, &|_, _| skirt);
    }
}
