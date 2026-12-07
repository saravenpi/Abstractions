//! The shapes every piece of the base is built of: boxes upright or turned, square bars, and sixteen-sided
//! drums. Every edge of them is chamfered by [`BEVEL`], so that it catches the light as a real edge does,
//! and each keeps its box, which the draft makes solid.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::block::Block;
use super::paint::Paint;
use super::soup::Soup;
use super::tune::BEVEL;

/// Sides of a drum.
const SIDES: usize = 16;

/// Returns the width in metres of the chamfer of a shape of size `size`: [`BEVEL`], or less on a thin one.
pub(super) fn chamfer(size: Vec3) -> f32 {
    BEVEL.0.min(size.min_element() * BEVEL.1)
}

impl Soup {
    /// Adds the closed box `block`, turned as it is, its edges chamfered.
    pub fn block(&mut self, block: Block, paint: Paint) {
        self.chamfered(block, paint);
        self.body(block);
    }

    /// Adds an upright closed box between two corners, its edges chamfered.
    pub fn slab(&mut self, lo: Vec3, hi: Vec3, paint: Paint) {
        self.block(Block::between(lo, hi), paint);
    }

    /// Adds a four-sided bar of half width `half` from `a` to `b`, closed at both ends, its edges chamfered.
    pub fn beam(&mut self, a: Vec3, b: Vec3, half: f32, paint: Paint) {
        let along = (b - a).normalize_or(Vec3::Y);
        let side = along.any_orthonormal_vector() * half;
        self.block(Block::along(a, b, side, along.cross(side)), paint);
    }

    /// Adds an upright sixteen-sided drum of `radius` and `height` whose base is centred on `foot`,
    /// closed at both ends and chamfered round both rims, with the box around it as its body.
    pub fn drum(&mut self, foot: Vec3, radius: f32, height: f32, paint: Paint) {
        let c = chamfer(Vec3::new(radius * 2.0, height, radius * 2.0));
        let rings = [
            (radius - c, 0.0),
            (radius, c),
            (radius, height - c),
            (radius - c, height),
        ];
        for i in 0..SIDES {
            self.drum_side(foot, i, &rings, paint);
        }
        let reach = Vec3::new(radius, 0.0, radius);
        self.body(Block::between(
            foot - reach,
            foot + reach + Vec3::Y * height,
        ));
    }

    /// Adds side `i` of a drum standing on `foot` whose wall runs through the rings `rings`, each a radius
    /// and a height: the bottom chamfer, the wall, the top chamfer, and the two slices of the caps.
    fn drum_side(&mut self, foot: Vec3, i: usize, rings: &[(f32, f32); 4], paint: Paint) {
        let ring = |k: usize, (radius, up): (f32, f32)| {
            let turn = (k % SIDES) as f32 * TAU / SIDES as f32;
            foot + Vec3::new(turn.cos() * radius, up, turn.sin() * radius)
        };
        let middle = ((i as f32 + 0.5) * TAU / SIDES as f32).sin_cos();
        let out = Vec3::new(middle.1, 0.0, middle.0);
        for (k, pair) in rings.windows(2).enumerate() {
            let (lo, hi) = (pair[0], pair[1]);
            let p = [ring(i, lo), ring(i + 1, lo), ring(i + 1, hi), ring(i, hi)];
            let tilt = Vec3::Y * (k as f32 - 1.0);
            self.facets(p, out + tilt, paint, k != 1);
        }
        let (bottom, top) = (rings[0], rings[3]);
        self.facet(
            [foot, ring(i, bottom), ring(i + 1, bottom)],
            Vec3::NEG_Y,
            paint,
            false,
        );
        let lid = foot + Vec3::Y * top.1;
        self.facet([lid, ring(i, top), ring(i + 1, top)], Vec3::Y, paint, false);
    }
}
