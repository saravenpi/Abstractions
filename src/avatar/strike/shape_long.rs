//! The long and two-handed tool figures, the greatsword, the glaive and the maul, and the pickaxe.
//! Each is sized from its build and ends at its reach, so the drawn tip is where the blow lands.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::shape::{Part, rod};
use super::shape_mesh::FormMesh;
use crate::craft::build::Build;

/// Returns a part of `mesh` centred at `at`, `size` across, turned by `rot`, painted `paint`.
fn piece(mesh: FormMesh, at: Vec3, size: Vec3, (rot, paint): (Quat, usize)) -> Part {
    Part {
        mesh,
        at,
        size,
        rot,
        paint,
    }
}

/// Returns a head part of `mesh` on the axis, spanning `from` to `to` along +Y, `wide` across and
/// `thick` deep.
fn span(mesh: FormMesh, (from, to): (f32, f32), wide: f32, thick: f32) -> Part {
    let at = Vec3::Y * ((from + to) * 0.5);
    let size = Vec3::new(wide, to - from, thick);
    piece(mesh, at, size, (Quat::IDENTITY, 1))
}

/// Returns the two points that finish a crossguard `wide` across at height `y`, `deep` thick:
/// one points out along +X, the other along -X.
fn quillons(y: f32, wide: f32, deep: f32) -> [Part; 2] {
    let long = (wide * 0.2).max(0.04);
    let size = Vec3::new(0.03, long, deep);
    let out = wide * 0.5 + long * 0.5;
    let tip = |sign: f32| {
        let turn = Quat::from_rotation_z(-sign * FRAC_PI_2);
        piece(
            FormMesh::Point,
            Vec3::new(sign * out, y, 0.0),
            size,
            (turn, 2),
        )
    };
    [tip(1.0), tip(-1.0)]
}

/// Returns the hilt of a greatsword under a guard at `guard` with a blade `width` wide: a long
/// grip, its pommel, the crossguard and its two points.
fn hilt(build: &Build, shift: f32, guard: f32, width: f32) -> Vec<Part> {
    let (grip, bore) = (build.grip, build.shaft.diameter);
    let guard_w = (width * 3.4).max(0.24);
    let pommel = build.counterweight.map_or(bore * 1.6, |w| {
        (w.mass / w.material.density).cbrt().max(bore * 1.6)
    });
    let base = shift - grip;
    let bar = Vec3::new(guard_w, 0.03, bore * 1.4);
    let mut out = vec![
        rod(base, guard, bore * 1.05, 0),
        rod(base - bore * 0.9, base + bore * 0.3, pommel, 2),
        piece(FormMesh::Cube, Vec3::Y * guard, bar, (Quat::IDENTITY, 2)),
    ];
    out.extend(quillons(guard, guard_w, bore * 1.2));
    out
}

/// Returns a two-handed greatsword reaching `build.reach()`: its hilt, a narrow unsharpened
/// ricasso, then a broad blade and its point.
pub(super) fn great(build: &Build, shift: f32) -> Vec<Part> {
    let (size, reach) = (build.head.size(), shift + build.reach());
    let guard = shift + (build.shaft.length * 0.12).clamp(0.08, 0.14);
    let width = (size * 0.5).clamp(0.06, 0.11);
    let thick = (size * 0.12).clamp(0.016, 0.03);
    let ricasso = guard + (reach - guard) * 0.14;
    let body = ricasso + (reach - ricasso) * 0.82;
    let mut out = hilt(build, shift, guard, width);
    out.extend([
        span(FormMesh::Cube, (guard, ricasso), width * 0.62, thick * 1.2),
        span(FormMesh::Blade, (ricasso, body), width, thick),
        span(FormMesh::Point, (body, reach), width, thick),
    ]);
    out
}

/// Returns a glaive reaching `build.reach()`: a long haft, a bound collar, a single-edged blade
/// set forward of the haft with its point, and a hook on its spine.
pub(super) fn glaive(build: &Build, shift: f32) -> Vec<Part> {
    let (grip, bore, size) = (build.grip, build.shaft.diameter, build.head.size());
    let blade = (size * 2.4).clamp(0.28, 0.5);
    let width = (size * 0.75).clamp(0.07, 0.12);
    let thick = (size * 0.1).clamp(0.012, 0.024);
    let foot = shift + build.reach() - blade;
    let (x, hook) = (width * 0.3, width * 0.5);
    let flat = (Quat::IDENTITY, 1);
    let edge = Vec3::new(width, blade * 0.72, thick);
    let tip = Vec3::new(width * 0.7, blade * 0.28, thick);
    let spur = Vec3::new(x - width * 0.5 - hook * 0.5, foot + blade * 0.18, 0.0);
    let back = (Quat::from_rotation_z(FRAC_PI_2), 1);
    let low = Vec3::new(x, foot + blade * 0.36, 0.0);
    let high = Vec3::new(x, foot + blade * 0.86, 0.0);
    let barb = Vec3::new(0.02, hook, thick * 1.4);
    vec![
        rod(shift - grip, foot + 0.02, bore, 0),
        rod(foot - 0.06, foot + 0.01, bore * 1.45, 2),
        piece(FormMesh::Wedge, low, edge, flat),
        piece(FormMesh::Point, high, tip, flat),
        piece(FormMesh::Point, spur, barb, back),
    ]
}

/// Returns a maul reaching `build.reach()`: a long thick haft with metal langets, a bound collar
/// and a wide block head whose two striking faces step in, so the flat-shaded edges catch light.
pub(super) fn maul(build: &Build, shift: f32) -> Vec<Part> {
    let (grip, bore) = (build.grip, build.shaft.diameter);
    let size = build.head.size();
    let height = size.max(bore * 3.0);
    let wide = (size * 2.4).max(bore * 6.0);
    let neck = shift + build.reach() - height * 0.5;
    let under = neck - height * 0.5;
    let face = Vec3::new(wide * 0.25, height * 0.82, height * 0.82);
    let side = |sign: f32| {
        let at = Vec3::new(sign * wide * 0.375, neck, 0.0);
        piece(FormMesh::Cube, at, face, (Quat::IDENTITY, 1))
    };
    let strip = Vec3::new(bore * 0.25, 0.16, bore * 0.7);
    let langet = |sign: f32| {
        let at = Vec3::new(sign * bore * 0.55, under - 0.09, 0.0);
        piece(FormMesh::Cube, at, strip, (Quat::IDENTITY, 2))
    };
    let core = Vec3::new(wide * 0.5, height, height);
    vec![
        rod(shift - grip, neck + 0.01, bore, 0),
        rod(under - 0.06, under, bore * 1.4, 2),
        langet(1.0),
        langet(-1.0),
        piece(FormMesh::Cube, Vec3::Y * neck, core, (Quat::IDENTITY, 1)),
        side(1.0),
        side(-1.0),
    ]
}

/// Returns a pickaxe: a haft, a bound socket at its end and the head across it, a point reaching out
/// on each side, as long together as the head of the build and as thick as its base.
pub(super) fn pick(build: &Build, shift: f32) -> Vec<Part> {
    let (grip, bore, size) = (build.grip, build.shaft.diameter, build.head.size());
    let neck = shift + build.shaft.length;
    let thick = (size * 0.25).max(bore * 1.3);
    let arm = (size * 0.5).max(bore * 3.0);
    let socket = Vec3::new(bore * 2.2, thick * 1.6, bore * 2.2);
    let point = |sign: f32| {
        let at = Vec3::new(sign * (bore + arm * 0.5), neck, 0.0);
        let out = Quat::from_rotation_z(-sign * FRAC_PI_2);
        piece(FormMesh::Point, at, Vec3::new(thick, arm, thick), (out, 1))
    };
    vec![
        rod(shift - grip, neck + thick * 0.5, bore, 0),
        piece(FormMesh::Cube, Vec3::Y * neck, socket, (Quat::IDENTITY, 2)),
        point(1.0),
        point(-1.0),
    ]
}
