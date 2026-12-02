//! The rock around the mouth of a cave, by the kind of mouth: a cliff mouth gets a ring of boulders
//! and an overhanging brow on the uphill side, a sinkhole a rim of rubble as a collapse leaves, an arch
//! a span of rock across the hole. The back of every hole, where the ramp starts, stays open.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::kind::Mouth;
use super::mesh::rock_color;
use super::mouth::Rim;
use super::plan::CavePlan;
use crate::universe::hash::{Rng, child};

/// Metres a boulder stands back from the rim of the hole.
const SET_BACK: f32 = 1.3;

/// Cosine of the turn from the way in beyond which the rim is left bare: the back of the hole,
/// where the ramp starts, stays open to walk in and out.
const OPEN_BACK: f32 = -0.35;

/// Metres the brow of a cliff mouth reaches out over the hole.
const OVERHANG: f32 = 1.4;

/// Share of the hole radius the arch stands toward the brow, clear of the way in at the back.
const ARCH_AHEAD: f32 = 0.45;

/// Stones along an arch.
const ARCH_STONES: usize = 9;

/// Adds a faceted low-poly boulder around `center` with half-sizes `radii`.
fn add_boulder(buf: &mut ShellBuf, center: Vec3, radii: Vec3, col: [f32; 4], seed: u64) {
    let mut rng = Rng::new(seed);
    let ring: [Vec3; 6] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 6.0;
        let j = 0.82 + rng.unit() as f32 * 0.34;
        center + Vec3::new(a.cos() * radii.x * j, 0.0, a.sin() * radii.z * j)
    });
    let (top, bot) = (center + Vec3::Y * radii.y, center - Vec3::Y * radii.y * 0.7);
    for k in 0..6 {
        let (a, b) = (ring[k], ring[(k + 1) % 6]);
        buf.push_tri((a, b, top), (a + b + top) / 3.0 - center, col);
        buf.push_tri((b, a, bot), (a + b + bot) / 3.0 - center, col);
    }
}

/// Returns the end of an edge of `rim` furthest along the flat direction `way`.
fn rim_toward(rim: &Rim, way: Vec2) -> Option<Vec3> {
    let flat = |p: &Vec3| Vec2::new(p.x, p.z).normalize_or_zero();
    let ends = rim.edges.iter().flatten().copied();
    ends.max_by(|p, q| flat(p).dot(way).total_cmp(&flat(q).dot(way)))
}

/// Adds `count` boulders of half-size `size` to `size * 1.6` on the ground just outside the rim of
/// the mouth of `plan`, around the brow and the sides, never at the back where the ramp starts.
fn add_ring(buf: &mut ShellBuf, (plan, rim): (&CavePlan, &Rim), count: usize, size: f32) {
    let mut rng = Rng::new(child(plan.seed, 0xB01D));
    for k in 0..count {
        let a = TAU * k as f32 / count as f32;
        let way = Vec2::new(a.cos(), a.sin());
        let grow = Vec3::new(rng.unit() as f32, rng.unit() as f32, rng.unit() as f32) * 0.6;
        let r = Vec3::new(size, size * 0.75, size) * (Vec3::ONE + grow);
        let Some(lip) = rim_toward(rim, way).filter(|_| way.dot(plan.forward()) > OPEN_BACK) else {
            continue;
        };
        let pos = lip + Vec3::new(way.x * SET_BACK, 0.15, way.y * SET_BACK);
        let col = rock_color(plan.kind, pos, plan.seed, 0.2);
        add_boulder(buf, pos, r, col, child(plan.seed, 0xC01 + k as u64));
    }
}

/// Adds the brow of a cliff mouth: three wide flat slabs on the rim at the head of the way in,
/// reaching out over the hole so the mouth opens under an overhang.
fn add_overhang(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    let ahead = plan.forward();
    for (k, turn) in [-0.45_f32, 0.0, 0.45].into_iter().enumerate() {
        let way = Vec2::from_angle(turn).rotate(ahead);
        let Some(lip) = rim_toward(rim, way) else {
            continue;
        };
        let pos = lip + Vec3::new(-way.x * OVERHANG, 0.4, -way.y * OVERHANG);
        let col = rock_color(plan.kind, pos, plan.seed, 0.6);
        let slab = Vec3::new(2.0, 0.7, 2.0);
        add_boulder(buf, pos, slab, col, child(plan.seed, 0xB70 + k as u64));
    }
}

/// Adds a rock arch across the hole of `plan`: stones on a half circle from the rim on its left to
/// the rim on its right, standing toward the brow so the way in at the back passes under nothing.
fn add_arch(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    let (ahead, across) = (plan.forward(), plan.forward().perp());
    let (Some(left), Some(right)) = (rim_toward(rim, across), rim_toward(rim, -across)) else {
        return;
    };
    let shift = Vec3::new(ahead.x, 0.0, ahead.y) * (plan.hole() * ARCH_AHEAD);
    let rise = plan.hole() * 0.8 + 1.0;
    for k in 0..ARCH_STONES {
        let t = k as f32 / (ARCH_STONES - 1) as f32;
        let at = left.lerp(right, t) + shift + Vec3::Y * ((t * PI).sin() * rise - 0.3);
        let col = rock_color(plan.kind, at, plan.seed, 0.5);
        let stone = Vec3::new(1.1, 0.9, 1.1) * (1.25 - (t * PI).sin() * 0.25);
        add_boulder(buf, at, stone, col, child(plan.seed, 0xA4C + k as u64));
    }
}

/// Adds the rock around the mouth of `plan` that its kind of mouth has, on the `rim` of its hole.
pub(super) fn add_entrance(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    match plan.mouth {
        Mouth::Cliff => {
            add_ring(buf, (plan, rim), 12, 1.2);
            add_overhang(buf, plan, rim);
        }
        Mouth::Sinkhole => add_ring(buf, (plan, rim), 22, 0.55),
        Mouth::Arch => {
            add_ring(buf, (plan, rim), 8, 1.0);
            add_arch(buf, plan, rim);
        }
    }
}
