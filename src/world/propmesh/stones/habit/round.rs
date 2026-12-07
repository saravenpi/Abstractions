//! The rounded habits of a mineral node: grape-like lumps as malachite and kidney hematite grow, branching
//! twigs as native copper grows, and one massive lump with no crystal faces. A broken lump shows a flat fresh
//! fracture where its top was knocked off.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::blob::{Blob, cuts};
use super::super::lathe::Lathe;
use super::super::{Facet, span};
use super::{Grown, painter, spot};
use crate::world::shapes::FlatMesh;

/// Adds rounded lumps sitting on each other: seven whole, four smaller once broken, each cut flat on top.
pub(super) fn grapes(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    let count = if g.whole { 7 } else { 4 };
    for k in 0..count {
        let (at, s) = (spot(g.seed, k, 7, 0.0), g.seed.wrapping_add(53 * k as u32));
        let r = span(s, 7, [0.2, 0.26]) * (at.size * g.kept()).sqrt();
        let fracture = if g.whole {
            Vec::new()
        } else {
            cuts(s, 1, [0.55, 0.65], 0.95)
        };
        Blob {
            centre: at.foot + Vec3::Y * (0.45 * r),
            radii: Vec3::new(r, 0.85 * r, r),
            level: 1,
            wobble: 0.05,
            seed: s,
            cuts: fracture,
        }
        .add(m, &paint);
    }
}

/// Adds a thin four-sided stem from `base` leaning `lean` per metre up, of foot radius `r` and height `h`.
fn stem(
    m: &mut FlatMesh,
    (base, lean): (Vec3, Vec2),
    [r, h]: [f32; 2],
    seed: u32,
    paint: &dyn Fn(&Facet) -> [f32; 4],
) {
    let rings = vec![[-0.03, r], [0.85 * h, 0.6 * r]];
    let (tilt, sides) = (Vec2::ZERO, 4);
    Lathe {
        base,
        sides,
        rings,
        apex: h,
        lean,
        tilt,
        wobble: 0.1,
        seed,
    }
    .add(m, paint);
}

/// Adds three branching stems leaning out, each with two side twigs while the node is whole.
pub(super) fn twigs(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    for k in 0..3_u32 {
        let s = g.seed.wrapping_add(41 * k);
        let a = TAU * k as f32 / 3.0 + span(s, 1, [-0.5, 0.5]);
        let out = Vec2::new(a.cos(), a.sin());
        let lean = out * span(s, 2, [0.3, 0.7]);
        let h = span(s, 3, [0.5, 0.8]) * g.kept();
        let base = Vec3::new(out.x, 0.0, out.y) * 0.08;
        stem(m, (base, lean), [0.05, h], s, &paint);
        for j in (0..2_u32).filter(|_| g.whole) {
            let t = h * (0.4 + 0.3 * j as f32);
            let from = base + Vec3::new(lean.x * t, t, lean.y * t);
            let side = Vec2::new(-out.y, out.x) * (1.0 - 2.0 * j as f32);
            stem(
                m,
                (from, lean + 0.6 * side),
                [0.03, 0.4 * h],
                s ^ (j + 1),
                &paint,
            );
        }
    }
}

/// Adds one massive lump with a few flat faces and a smaller lump fused to its side; once broken both are
/// smaller and the big one is cut flat on top.
pub(super) fn lump(m: &mut FlatMesh, g: &Grown) {
    let paint = painter(g.tone);
    let size = g.kept().sqrt();
    let faces = if g.whole {
        cuts(g.seed, 3, [0.62, 0.8], 0.6)
    } else {
        cuts(g.seed, 4, [0.55, 0.65], 0.95)
    };
    let big = Blob {
        centre: Vec3::Y * (0.16 * size),
        radii: Vec3::new(0.36, 0.3, 0.33) * size,
        level: 1,
        wobble: 0.1,
        seed: g.seed,
        cuts: faces,
    };
    big.add(m, &paint);
    let (turn, small) = (span(g.seed, 5, [0.0, TAU]), g.seed ^ 0x55);
    let side = Blob {
        centre: Vec3::new(turn.cos() * 0.3, 0.06, turn.sin() * 0.3) * size,
        radii: Vec3::new(0.18, 0.14, 0.16) * size,
        level: 0,
        wobble: 0.12,
        seed: small,
        cuts: cuts(small, 2, [0.6, 0.75], 0.6),
    };
    side.add(m, &paint);
}
