//! The marks that spread: a ring of shock that faces the eye or lies on the ground, the cracks and
//! the dust of a heavy foot, and the lines a dodging body leaves behind it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::fx::Effect;
use super::shape::{Quad, View, band, curve, least, rgba};
use super::tune::{CRACKS, DASH_HEIGHTS, DASH_LEAST, RING_LIFT, RING_SEGMENTS, RING_WIDTH};
use crate::condition::luck;

/// Returns the two ways across the plane a ring of `effect` lies in and its centre: across its axis
/// and [`RING_LIFT`] over the ground when `laid`, else the plane of the picture.
fn plane(effect: &Effect, view: &View, laid: bool) -> (Vec3, Vec3, Vec3) {
    if !laid {
        return (view.right, view.up, effect.at);
    }
    let axis = effect.axis.normalize_or(view.up);
    let (u, v) = axis.any_orthonormal_pair();
    (u, v, effect.at + axis * RING_LIFT)
}

/// Draws the ring of `effect`: laid on the ground across its axis when `laid`, else facing the eye.
/// It runs out fast and slows, thins as it goes, and its outer edge is its brightest. Returns the
/// quads written.
pub fn ring(effect: &Effect, view: &View, laid: bool, out: &mut [Quad]) -> usize {
    let share = effect.share();
    let (_, fade) = curve(share);
    let size = effect.spec.size.max(least(view, effect.at));
    let (u, v, centre) = plane(effect, view, laid);
    let radius = size * (0.25 + 0.75 * (1.0 - (1.0 - share).powi(3)));
    let width = (size * RING_WIDTH * (1.0 - share)).max(least(view, centre) / 3.0);
    let (inner, outer) = (radius - 0.5 * width, radius + 0.5 * width);
    let n = RING_SEGMENTS.min(out.len());
    let at = |k: usize| {
        let angle = TAU * k as f32 / n as f32;
        u * angle.cos() + v * angle.sin()
    };
    for (i, quad) in out.iter_mut().take(n).enumerate() {
        let (a, b) = (at(i), at(i + 1));
        *quad = Quad {
            corners: [a * inner, b * inner, b * outer, a * outer].map(|p| centre + p),
            base: rgba(effect.spec.colour, 0.4 * fade),
            tip: rgba(effect.spec.colour, fade),
        };
    }
    n
}

/// Draws the cracks of `effect` on the ground across its axis: [`CRACKS`] jagged lines out from its
/// place, opened in the first tenth of its life, held, then faded over its second half. Returns the
/// quads written.
pub fn cracks(effect: &Effect, out: &mut [Quad]) -> usize {
    let share = effect.share();
    let open = (share / 0.1).min(1.0);
    let colour = rgba(effect.spec.colour, (2.0 * (1.0 - share)).min(1.0));
    let axis = effect.axis.normalize_or(Vec3::Y);
    let (u, v) = axis.any_orthonormal_pair();
    let centre = effect.at + axis * 0.5 * RING_LIFT;
    let n = CRACKS.min(out.len() / 2);
    for i in 0..n {
        let roll = |salt: u32| luck(effect.seed ^ (i as u32).wrapping_mul(0x85eb) ^ salt);
        let angle = TAU * (i as f32 + 0.6 * roll(1)) / n as f32;
        let way = u * angle.cos() + v * angle.sin();
        let long = effect.spec.size * (0.6 + 0.4 * roll(2)) * open;
        let mid = centre + way * 0.5 * long + axis.cross(way) * 0.25 * long * (roll(3) - 0.5);
        let width = 0.08 * effect.spec.size;
        let quad = |corners| Quad {
            corners,
            base: colour,
            tip: colour,
        };
        out[2 * i] = quad(band(centre, mid, (width, 0.6 * width), axis));
        out[2 * i + 1] = quad(band(mid, centre + way * long, (0.6 * width, 0.0), axis));
    }
    2 * n
}

/// Draws the `count` puffs of dust of `effect`: diamonds facing the eye, thrown out round its place
/// and rising, swelling and thinning as they go. Returns the quads written.
pub fn puffs(effect: &Effect, view: &View, count: u8, out: &mut [Quad]) -> usize {
    let share = effect.share();
    let (grow, _) = curve(share);
    let axis = effect.axis.normalize_or(view.up);
    let (u, v) = axis.any_orthonormal_pair();
    let size = effect.spec.size;
    let colour = rgba(effect.spec.colour, 0.55 * (1.0 - share));
    let n = usize::from(count).min(out.len());
    for (i, quad) in out.iter_mut().take(n).enumerate() {
        let roll = |salt: u32| luck(effect.seed ^ (i as u32).wrapping_mul(0xc2b2) ^ salt);
        let angle = TAU * (i as f32 + roll(1)) / n as f32;
        let way = u * angle.cos() + v * angle.sin();
        let at = effect.at + way * size * (0.3 + 0.9 * grow) + axis * size * (0.2 + 0.6 * share);
        let half = size * (0.35 + 0.45 * share) * (0.7 + 0.3 * roll(2));
        let spin = roll(3) * TAU;
        let r = (view.right * spin.cos() + view.up * spin.sin()) * half;
        let w = (view.up * spin.cos() - view.right * spin.sin()) * half;
        *quad = Quad {
            corners: [at - w, at + r, at + w, at - r],
            base: colour,
            tip: colour,
        };
    }
    n
}

/// Draws the lines of the dodge of `effect`: one at each of [`DASH_HEIGHTS`] over the feet, from
/// where the body was to just behind where it is, their tails catching up as they die. Nothing
/// until the body moved [`DASH_LEAST`]. Returns the quads written.
pub fn dash(effect: &Effect, view: &View, out: &mut [Quad]) -> usize {
    let share = effect.share();
    let along = effect.to - effect.at;
    let span = along.length();
    if span < DASH_LEAST {
        return 0;
    }
    let (axis, way) = (effect.axis.normalize_or(view.up), along / span);
    let n = DASH_HEIGHTS.len().min(out.len());
    for (k, quad) in out.iter_mut().take(n).enumerate() {
        let lift = axis * DASH_HEIGHTS[k];
        let lag = (share + 0.15 * (k % 2) as f32).min(1.0);
        let (from, to) = (
            effect.at + lift + along * lag,
            effect.to + lift - way * 0.25,
        );
        let width = effect.spec.size.max(least(view, to) / 3.0);
        *quad = Quad {
            corners: band(from, to, (0.0, width), view.eye - to),
            base: rgba(effect.spec.colour, 0.0),
            tip: rgba(effect.spec.colour, 0.8 * (1.0 - share)),
        };
    }
    n
}
