//! Procedural craggy meshes for belt asteroids and comet nuclei: subdivided icospheres shaped by
//! their form, with deterministic 3D ridge and crater-bowl displacement, crease-smoothed normals,
//! vertex regolith ambient occlusion, and the object-space place of each vertex in the uv sets,
//! which `rock.wesl` reads to shade the pits of the surface.

use std::collections::HashMap;
use std::f32::consts::GOLDEN_RATIO;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::render::belt::form::{Form, Relief, radius};

/// Subdivision level of comet nucleus meshes: 80 -> 320 faces.
const LEVEL: u32 = 2;

/// Number of crater bowls carved into each rock.
const CRATERS: u32 = 6;

/// Base icosahedron vertex positions before normalisation.
const BASE_VERTS: [[f32; 3]; 12] = [
    [-1.0, GOLDEN_RATIO, 0.0],
    [1.0, GOLDEN_RATIO, 0.0],
    [-1.0, -GOLDEN_RATIO, 0.0],
    [1.0, -GOLDEN_RATIO, 0.0],
    [0.0, -1.0, GOLDEN_RATIO],
    [0.0, 1.0, GOLDEN_RATIO],
    [0.0, -1.0, -GOLDEN_RATIO],
    [0.0, 1.0, -GOLDEN_RATIO],
    [GOLDEN_RATIO, 0.0, -1.0],
    [GOLDEN_RATIO, 0.0, 1.0],
    [-GOLDEN_RATIO, 0.0, -1.0],
    [-GOLDEN_RATIO, 0.0, 1.0],
];

/// Base icosahedron triangle indices wound counter-clockwise outward.
const BASE_FACES: [[u32; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// Returns smooth 3D value noise in `[0, 1)` at `p` for `seed`.
fn noise3(p: Vec3, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let corner = |dx: f32, dy: f32, dz: f32| {
        let c = (cell + Vec3::new(dx, dy, dz)).as_ivec3();
        let mut h = (c.x as u32).wrapping_mul(1_597_334_677)
            ^ (c.y as u32).wrapping_mul(3_812_015_801)
            ^ (c.z as u32).wrapping_mul(2_798_796_415)
            ^ seed.wrapping_mul(0x9E37_79B9);
        h = (h ^ (h >> 16)).wrapping_mul(0x85EB_CA6B);
        h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
        ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
    };
    let lerp_x = |dy: f32, dz: f32| {
        let a = corner(0.0, dy, dz);
        a + (corner(1.0, dy, dz) - a) * u.x
    };
    let lerp_y = |dz: f32| {
        let a = lerp_x(0.0, dz);
        a + (lerp_x(1.0, dz) - a) * u.y
    };
    let z0 = lerp_y(0.0);
    z0 + (lerp_y(1.0) - z0) * u.z
}

/// Returns signed 2-octave ridge displacement in `[-1, 1]` on unit direction `dir`.
fn ridge(dir: Vec3, seed: u32) -> f32 {
    let broad = 1.0 - (2.0 * noise3(dir * 1.9 + Vec3::splat(3.1), seed) - 1.0).abs();
    let fine = 1.0 - (2.0 * noise3(dir * 4.3 + Vec3::splat(7.7), seed ^ 0xA5A5) - 1.0).abs();
    (0.68 * broad + 0.32 * fine) * 2.0 - 1.0
}

/// Returns signed crater-bowl and rim displacement at unit direction `dir`.
fn crater(dir: Vec3, seed: u32) -> f32 {
    let mut sum = 0.0_f32;
    for k in 0..CRATERS {
        let s = seed.wrapping_add(k.wrapping_mul(0x045D_9F3B) + 17);
        let center = Vec3::new(
            noise3(Vec3::X, s) * 2.0 - 1.0,
            noise3(Vec3::Y, s) * 2.0 - 1.0,
            noise3(Vec3::Z, s) * 2.0 - 1.0,
        )
        .normalize_or(Vec3::Y);
        let radius = 0.24 + 0.22 * noise3(Vec3::splat(2.0), s);
        let d = (dir - center).length() / radius;
        if d < 1.35 {
            let bowl = -(1.0 - (d / 0.92).min(1.0).powi(2));
            let rim = 0.28 * (-((d - 1.0) / 0.22).powi(2)).exp();
            sum += bowl + rim;
        }
    }
    sum
}

/// Returns a deduplicated unit icosphere subdivided `level` times as vertices and triangle indices.
fn icosphere(level: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut verts: Vec<Vec3> = BASE_VERTS
        .into_iter()
        .map(|p| Vec3::from_array(p).normalize())
        .collect();
    let mut faces = BASE_FACES.to_vec();
    for _ in 0..level {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut mid = |a: u32, b: u32| {
            let key = (a.min(b), a.max(b));
            *cache.entry(key).or_insert_with(|| {
                let p = (verts[a as usize] + verts[b as usize]).normalize();
                verts.push(p);
                (verts.len() - 1) as u32
            })
        };
        let mut next = Vec::with_capacity(faces.len() * 4);
        for [a, b, c] in faces {
            let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
            next.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
        faces = next;
    }
    (verts, faces)
}

/// Returns area-weighted crease-smoothed vertex normals for indexed `verts` and `tris`.
fn smooth_normals(verts: &[Vec3], tris: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let mut acc = vec![Vec3::ZERO; verts.len()];
    for &[a, b, c] in tris {
        let (pa, pb, pc) = (verts[a as usize], verts[b as usize], verts[c as usize]);
        let weighted = (pb - pa).cross(pc - pa);
        acc[a as usize] += weighted;
        acc[b as usize] += weighted;
        acc[c as usize] += weighted;
    }
    acc.into_iter()
        .zip(verts)
        .map(|(n, p)| n.normalize_or(p.normalize_or(Vec3::Y)).to_array())
        .collect()
}

/// Builds a craggy mesh of `form` at `level` subdivisions, with ridge and crater `relief`, smooth
/// normals, vertex AO, and the vertex place in both uv sets: `x` and `y` in the first, `z` in the
/// second.
fn build_mesh(seed: u32, form: Form, relief: Relief, level: u32) -> Mesh {
    let (dirs, faces) = icosphere(level);
    let mut colors = Vec::with_capacity(dirs.len());
    let verts: Vec<Vec3> = dirs
        .into_iter()
        .map(|dir| {
            let r = ridge(dir, seed);
            let c = crater(dir, seed);
            let disp: f32 = 1.0 + relief.ridge * r + relief.crater * c;
            let ao =
                (relief.ao + (1.0 - relief.ao) * (0.55 + 0.3 * r + 0.35 * c)).clamp(relief.ao, 1.0);
            colors.push([ao, ao, ao, 1.0]);
            dir * (radius(form, dir) * disp.max(0.45)) * form.stretch()
        })
        .collect();
    let normals = smooth_normals(&verts, &faces);
    let uv_a: Vec<[f32; 2]> = verts.iter().map(|v| [v.x, v.y]).collect();
    let uv_b: Vec<[f32; 2]> = verts.iter().map(|v| [v.z, 0.0]).collect();
    let positions: Vec<[f32; 3]> = verts.iter().map(Vec3::to_array).collect();
    let indices: Vec<u32> = faces.into_iter().flatten().collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv_a)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Builds a craggy asteroid mesh of `form` for `seed`, subdivided `level` times.
pub(in crate::render::belt) fn rock(seed: u32, form: Form, level: u32) -> Mesh {
    build_mesh(seed, form, form.relief(), level)
}

/// Builds a craggy displaced icy-rock comet nucleus mesh.
pub(in super::super) fn nucleus() -> Mesh {
    build_mesh(
        0xC03E_7001,
        Form::Rounded,
        Relief {
            ridge: 0.24,
            crater: 0.16,
            ao: 0.42,
        },
        LEVEL,
    )
}
