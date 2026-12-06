//! The crystal habits of a mineral node: hexagonal prisms ending in a point, cubes grown through each other,
//! double pyramids and flat blades here, the rounded habits in [`round`]. Each crystal is a closed solid
//! sunk a little into the host rock, so the cluster stays watertight. A broken node keeps stumps: every
//! crystal is cut down to [`BROKEN`] of its height, with a flat top where the tip snapped off.

mod round;

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use bevy::prelude::*;

use super::lathe::Lathe;
use super::{Facet, span};
use crate::world::propmesh::tune::BROKEN;
use crate::world::rocks::Habit;
use crate::world::shapes::{FlatMesh, shade};

/// Thickness of a blade against its width, unitless: wolframite and ilmenite grow in thin plates.
const FLAT: f32 = 0.24;

/// What a cluster grows from: its seed, the sRGB colour of its mineral, and whether it is whole or broken.
pub(super) struct Grown {
    /// Seed of the sizes, turns and leans.
    pub(super) seed: u32,
    /// sRGB colour of the mineral.
    pub(super) tone: [f32; 3],
    /// True while no blow broke the node.
    pub(super) whole: bool,
}

impl Grown {
    /// Returns the share of its height a crystal keeps: all of it whole, [`BROKEN`] once broken.
    fn kept(&self) -> f32 {
        if self.whole { 1.0 } else { BROKEN }
    }
}

/// Where one crystal of a cluster stands: its foot, how far it leans per metre up along x and z, and its
/// size against the biggest.
struct Spot {
    /// Foot on the plane the node grows from, in metres.
    foot: Vec3,
    /// Lean per metre up.
    lean: Vec2,
    /// Size against the middle crystal, unitless.
    size: f32,
}

/// Returns the spot of crystal `k` of `count` drawn from `seed`: the first stands in the middle, upright and
/// the biggest, the others around it, leaning out by up to `splay` per metre up.
fn spot(seed: u32, k: usize, count: usize, splay: f32) -> Spot {
    if k == 0 {
        let lean = Vec2::new(span(seed, 1, [-0.06, 0.06]), span(seed, 2, [-0.06, 0.06]));
        let foot = Vec3::ZERO;
        return Spot {
            foot,
            lean,
            size: 1.0,
        };
    }
    let s = seed.wrapping_add(71 * k as u32);
    let a = TAU * k as f32 / (count - 1) as f32 + span(s, 3, [-0.4, 0.4]);
    let out = Vec2::new(a.cos(), a.sin());
    Spot {
        foot: Vec3::new(out.x, 0.0, out.y) * span(s, 4, [0.14, 0.3]),
        lean: out * span(s, 5, [0.3, 1.0]) * splay,
        size: span(s, 6, [0.45, 0.8]),
    }
}

/// Returns the painter of the faces of a crystal of sRGB colour `tone`: each face a little lighter or
/// darker, the faces turned up the lightest.
fn painter(tone: [f32; 3]) -> impl Fn(&Facet) -> [f32; 4] {
    move |f: &Facet| {
        shade(
            tone,
            0.84 + 0.06 * (f.corner % 3) as f32 + 0.06 * f.normal.y.max(0.0),
        )
    }
}

/// Adds the crystals of habit `habit` grown as `g` to `m`.
pub(super) fn grow(m: &mut FlatMesh, habit: Habit, g: &Grown) {
    match habit {
        Habit::Prism => prisms(m, g),
        Habit::Cube => cubes(m, g),
        Habit::Octahedron => pyramids(m, g),
        Habit::Blade => blades(m, g),
        Habit::Botryoid => round::grapes(m, g),
        Habit::Dendrite => round::twigs(m, g),
        Habit::Massive => round::lump(m, g),
    }
}

/// Adds five hexagonal prisms, each ending in a six-sided point, as quartz grows.
fn prisms(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    for k in 0..5 {
        let (at, s) = (spot(g.seed, k, 5, 0.45), g.seed.wrapping_add(31 * k as u32));
        let r = span(s, 7, [0.1, 0.14]) * at.size;
        let h = span(s, 8, [0.85, 1.15]) * at.size;
        let top = h * g.kept();
        let rings = vec![[-0.12, r], [(0.78 * h).min(top), r]];
        let (base, lean, tilt) = (at.foot, at.lean, Vec2::ZERO);
        let sides = 6;
        Lathe {
            base,
            sides,
            rings,
            apex: top,
            lean,
            tilt,
            wobble: 0.02,
            seed: s,
        }
        .add(m, &paint);
    }
}

/// Adds six cubes turned and tilted against each other, as galena and pyrite grow.
fn cubes(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    for k in 0..6 {
        let (at, s) = (spot(g.seed, k, 6, 0.25), g.seed.wrapping_add(37 * k as u32));
        let side = span(s, 7, [0.26, 0.34]) * at.size * g.kept().sqrt();
        let (r, top) = (side * FRAC_1_SQRT_2, 0.75 * side);
        let rings = vec![[-0.25 * side, r], [top, r]];
        let tilt = Vec2::new(span(s, 8, [-0.35, 0.35]), span(s, 9, [-0.35, 0.35]));
        let (base, lean, sides) = (at.foot, at.lean, 4);
        Lathe {
            base,
            sides,
            rings,
            apex: top,
            lean,
            tilt,
            wobble: 0.0,
            seed: s,
        }
        .add(m, &paint);
    }
}

/// Adds five four-sided double pyramids, their lower halves in the rock, as sulfur and chromite grow.
fn pyramids(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    for k in 0..5 {
        let (at, s) = (spot(g.seed, k, 5, 0.35), g.seed.wrapping_add(43 * k as u32));
        let r = span(s, 7, [0.14, 0.2]) * at.size;
        let h = span(s, 8, [0.55, 0.75]) * at.size;
        let mid = 0.45 * h;
        let rings = vec![[-0.08, 0.3 * r], [mid, r]];
        let (base, lean, tilt, sides) = (at.foot, at.lean, Vec2::ZERO, 4);
        let apex = (h * g.kept()).max(mid);
        Lathe {
            base,
            sides,
            rings,
            apex,
            lean,
            tilt,
            wobble: 0.03,
            seed: s,
        }
        .add(m, &paint);
    }
}

/// Adds six thin blades with chisel tips, turned every way, as wolframite and ilmenite grow.
fn blades(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    for k in 0..6 {
        let (at, s) = (spot(g.seed, k, 6, 0.5), g.seed.wrapping_add(47 * k as u32));
        let w = span(s, 7, [0.16, 0.22]) * at.size;
        let top = span(s, 8, [0.6, 0.9]) * at.size * g.kept();
        let mut unit = FlatMesh::default();
        let (rings, still) = (vec![[-0.1, w], [0.9 * top, w]], Vec2::ZERO);
        let (base, lean, tilt) = (Vec3::ZERO, still, still);
        Lathe {
            base,
            sides: 4,
            rings,
            apex: top,
            lean,
            tilt,
            wobble: 0.0,
            seed: s,
        }
        .add(&mut unit, &paint);
        let turn = Quat::from_rotation_y(span(s, 9, [0.0, TAU]));
        let (foot, lean) = (at.foot, at.lean);
        let place = move |p: Vec3| {
            let p = turn * (p * Vec3::new(1.0, 1.0, FLAT));
            foot + Vec3::new(p.x + lean.x * p.y, p.y, p.z + lean.y * p.y)
        };
        m.append_mapped(&unit, &place);
    }
}
