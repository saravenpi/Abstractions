//! The lip of a cave mouth: the ground turning down into the hole in a rounded fillet, ring by ring
//! from just inside the rim to the throat, and the bare rock the grass gives way to around the rim.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::mouth::{Rim, bearing};
use super::plan::CavePortal;
use super::ring::{RING_SIDES, Ring};
use super::tune::{CUT_REACH, LIP_BLEND, LIP_FILLET, LIP_RINGS};
use crate::universe::hash::child;

/// Metres the first ring of the lip lies inside the nearest rim around its bearing.
const INSET: f32 = 0.3;

/// Metres the first ring of the lip lies under the lowest rim around its bearing, so the wall never
/// folds over the ground.
const DROP: f32 = 0.2;

/// Metres the reach and the height of the lip may change from one side of a ring to the next: the
/// rim is a staircase of 2 m cells, and the lip rounds it off.
const SIDE_STEP: f32 = 0.35;

/// Radians the lip turns down at the back of the hole, where the ramp starts: about its slope, so the
/// way in stays walkable. Elsewhere it turns a quarter turn, down to the throat.
const BACK_TURN: f32 = 0.44;

/// Radians the lip turns down at the front of the hole, the brow over the way in: a quarter turn
/// there hung the brow 1.7 m under the rim and into the head room of the way in, so it turns as the
/// old throat did and the band slopes down from it to the roof of the tunnel.
const FRONT_TURN: f32 = 0.5;

/// Returns the share of bare rock the ground at chart position `at` takes around the mouth of
/// `portal`: all of it out to the cells its hole cuts, none past [`LIP_BLEND`] metres further, eased
/// between with a smoothstep, so the grass gives way to the rock of the lip with no edge.
pub fn rockiness(portal: &CavePortal, at: Vec2) -> f32 {
    let from = portal.hole() + CUT_REACH;
    let t = ((at.distance(portal.entry_xz) - from) / LIP_BLEND).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Returns true when a blade of grass at chart position `at` around the mouth of `portal` is kept: one
/// in as many as the share of the ground [`rockiness`] leaves to grass, picked by its place, so grass
/// thins out toward the lip and none grows on its bare rock.
pub fn keeps_grass(portal: &CavePortal, at: Vec2) -> bool {
    let key = child(u64::from(at.x.to_bits()), u64::from(at.y.to_bits()));
    (key >> 40) as f32 / (1u64 << 24) as f32 >= rockiness(portal, at)
}

/// Returns `values` round a ring, each lowered so no two sides next to each other differ by more than
/// [`SIDE_STEP`]: the lowest of every value plus that step for each side between. Never higher than a
/// value was, so the lip stays inside and under the rim.
fn eased(values: [f32; RING_SIDES]) -> [f32; RING_SIDES] {
    let n = RING_SIDES as i32;
    std::array::from_fn(|s| {
        let apart = |k: i32| {
            (k - s as i32)
                .rem_euclid(n)
                .min((s as i32 - k).rem_euclid(n))
        };
        (0..n)
            .map(|k| values[k as usize] + SIDE_STEP * apart(k) as f32)
            .fold(f32::INFINITY, f32::min)
    })
}

/// Returns, for each side of a ring round the mouth with the way in `forward`, the reach of the
/// nearest end of `rim` the wall joins to it, no further than `reach`, and the height of the lowest,
/// both eased round the ring, see [`eased`]. The ends a side is joined to are the ends of every rim
/// edge whose bearings, rounded to the sides as the wall rounds them, span it: so the wall never
/// rises from the rim, and on a slope the lip starts just under the rim over it. The lowest rim 0.6
/// rad round sat the lip 2 m under the back of a mouth on a hillside: a step down from the ground and
/// a crease where the lip met the wall.
fn rims(rim: &Rim, forward: Vec2, reach: f32) -> ([f32; RING_SIDES], [f32; RING_SIDES]) {
    let sides = RING_SIDES as i32;
    let side = |p: Vec3| (bearing(p, forward) / TAU * RING_SIDES as f32).round() as i32;
    let mut read = [(reach, f32::INFINITY); RING_SIDES];
    for &[a, b] in &rim.edges {
        let from = side(a);
        let turn = (side(b) - from + sides / 2).rem_euclid(sides) - sides / 2;
        let (near, low) = (a.xz().length().min(b.xz().length()), a.y.min(b.y));
        for k in 0..=turn.abs() {
            let r = &mut read[(from + k * turn.signum()).rem_euclid(sides) as usize];
            *r = (r.0.min(near), r.1.min(low));
        }
    }
    let lowest = read.iter().map(|r| r.1).fold(f32::INFINITY, f32::min);
    let read = read.map(|(near, low)| (near, if low.is_finite() { low } else { lowest }));
    (eased(read.map(|r| r.0)), eased(read.map(|r| r.1)))
}

/// Returns ring `k` of the [`LIP_RINGS`] of the lip of a mouth under `rim`, the way in `forward`, no
/// further than `reach`: on a fillet of radius [`LIP_FILLET`] from [`INSET`] inside and [`DROP`] under
/// the rim, turning down a quarter turn by the last ring at the sides, only [`BACK_TURN`] at the
/// back and [`FRONT_TURN`] at the front. It turns as the rings of the tunnel do: from the right of
/// the way in, over the brow ahead, to the left and the back, where the ramp starts.
pub fn lip(rim: &Rim, forward: Vec2, reach: f32, k: usize) -> Ring {
    let (near, low) = rims(rim, forward, reach);
    let u = k as f32 / LIP_RINGS as f32;
    std::array::from_fn(|s| {
        let theta = TAU * s as f32 / RING_SIDES as f32;
        let (back, front) = ((-theta.sin()).max(0.0), theta.sin().max(0.0));
        let ends = (BACK_TURN - FRAC_PI_2) * back + (FRONT_TURN - FRAC_PI_2) * front;
        let turn = u * (FRAC_PI_2 + ends);
        let inward = INSET + LIP_FILLET * turn.sin();
        let down = DROP + LIP_FILLET * (1.0 - turn.cos());
        let flat =
            (forward.perp() * theta.cos() + forward * theta.sin()) * (near[s] - inward).max(1.0);
        Vec3::new(flat.x, low[s] - down, flat.y)
    })
}
