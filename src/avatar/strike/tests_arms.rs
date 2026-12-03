//! Mesh tests of the weapon catalogue: every hand weapon of every tier reads as its figure, stays
//! within its triangle and part budgets, ends its drawn tip at its reach, and is one connected piece.

use bevy::prelude::*;

use super::shape::{Part, figure, parts};
use super::shape_mesh::Meshes;
use crate::craft::arms::tune::{HAND_PARTS, HAND_TRIANGLES, REACH_TOLERANCE};
use crate::craft::arms::{FORMS, Tier};
use crate::craft::build::Build;

/// How far apart two parts may be and still count as touching, in metres.
const TOUCH: f32 = 0.004;

/// Returns the `(min, max)` bounds of `part` with its rotation applied to its unit box corners.
fn bounds(part: &Part) -> (Vec3, Vec3) {
    let half = part.size * 0.5;
    let mut lo = Vec3::MAX;
    let mut hi = Vec3::MIN;
    for i in 0..8 {
        let sign = Vec3::new(
            if i & 1 == 0 { -1.0 } else { 1.0 },
            if i & 2 == 0 { -1.0 } else { 1.0 },
            if i & 4 == 0 { -1.0 } else { 1.0 },
        );
        let corner = part.at + part.rot * (half * sign);
        lo = lo.min(corner);
        hi = hi.max(corner);
    }
    (lo, hi)
}

/// Returns true when the bounds `a` and `b` overlap or lie within [`TOUCH`] of each other.
fn touch(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
    (a.0 - TOUCH).cmple(b.1).all() && (b.0 - TOUCH).cmple(a.1).all()
}

/// Returns how many parts are reached from the first by walking through touching parts.
fn reached(items: &[Part]) -> usize {
    let boxes: Vec<_> = items.iter().map(bounds).collect();
    let mut seen = vec![false; boxes.len()];
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(at) = stack.pop() {
        for next in 0..boxes.len() {
            if !seen[next] && touch(boxes[at], boxes[next]) {
                seen[next] = true;
                stack.push(next);
            }
        }
    }
    seen.iter().filter(|s| **s).count()
}

/// Returns every catalogue hand weapon with a head of each tier.
fn builds() -> Vec<(Build, crate::craft::build::Figure)> {
    let mut out = Vec::new();
    for form in &FORMS {
        for tier in Tier::ALL {
            let build = form.build(tier.sample()).expect("the form builds");
            out.push((build, form.figure));
        }
    }
    out
}

/// Every hand weapon reads as its figure and its drawn tip ends at its reach. The head of a pickaxe
/// lies across the shaft, so its top rises past the shaft and stays within the reach.
#[test]
fn weapons_read_as_their_figure_and_reach_their_tip() {
    for (build, expected) in builds() {
        assert_eq!(figure(&build), expected);
        let drawn = parts(&build, 0.0);
        let top = drawn.iter().map(|p| bounds(p).1.y).fold(f32::MIN, f32::max);
        let fits = match expected {
            crate::craft::build::Figure::Pickaxe => {
                top > build.shaft.length && top < build.reach() + REACH_TOLERANCE
            }
            _ => (top - build.reach()).abs() < REACH_TOLERANCE,
        };
        assert!(
            fits,
            "{expected:?}: tip {top} against reach {}",
            build.reach()
        );
    }
}

/// Every hand weapon stays within its part and triangle budgets.
#[test]
fn weapons_stay_within_budget() {
    let mut assets = Assets::<Mesh>::default();
    let kit = Meshes::new(&mut assets);
    let tris = |part: &Part| {
        let mesh = assets.get(kit.get(part.mesh)).expect("mesh loaded");
        mesh.indices().map_or(0, |i| i.len() / 3)
    };
    for (build, expected) in builds() {
        let drawn = parts(&build, 0.0);
        let total: usize = drawn.iter().map(tris).sum();
        assert!(
            drawn.len() <= HAND_PARTS,
            "{expected:?}: {} parts",
            drawn.len()
        );
        assert!(total <= HAND_TRIANGLES, "{expected:?}: {total} triangles");
    }
}

/// Every hand weapon is one piece: each part touches the rest, nothing floats.
#[test]
fn weapons_are_one_piece() {
    for (build, expected) in builds() {
        let drawn = parts(&build, 0.0);
        assert_eq!(
            reached(&drawn),
            drawn.len(),
            "{expected:?} has a floating part"
        );
    }
}
