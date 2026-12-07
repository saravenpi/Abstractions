//! The rock between the lip of a cave mouth and the first ring of its tunnel: the ramp, the walls
//! and the brow. It is cut into rings under a metre apart, roughened in slow waves, and kept under
//! the lowest ground any level draws past the hole, so no slab of the shell stands out of the grass.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::mesh::rock_color;
use super::mouth::Rim;
use super::plan::CavePlan;
use super::ring::RING_SIDES;
use super::tube::{Loop, quad};
use super::tune::CUT_REACH;
use crate::universe::hash::{Rng, child};

/// Metres between two rings of the band at most.
const STRIP: f32 = 0.9;

/// Metres the band stays under the lowest ground drawn near it past the hole.
const COVER: f32 = 0.35;

/// Metres around a vertex of the band read for the lowest ground over it: past the middle of every
/// triangle it is a corner of.
const NEAR: f32 = 0.7;

/// Metres the band is pushed into the rock at most, in the middle of its run: the roof the most, the
/// floor not at all, so the ramp stays smooth to walk.
const ROUGH: f32 = 0.25;

/// Returns frame position `p` kept [`COVER`] metres under the lowest ground any level of the chunk
/// draws within [`NEAR`] of it, read on the apron of `rim`, unless it lies well inside the hole of
/// `plan`, where no ground is drawn.
fn covered(rim: &Rim, plan: &CavePlan, p: Vec3) -> Vec3 {
    let open = p.xz().length() < plan.hole() - CUT_REACH;
    match rim.extent(p.xz(), NEAR) {
        Some((low, _)) if !open => p.with_y(p.y.min(low - COVER)),
        _ => p,
    }
}

/// Returns frame position `p`, on side `s` of a ring at share `t` of the way from the middle `from` of
/// the throat to the middle `to` of the first ring, pushed up to [`ROUGH`] metres away from the axis
/// between them by a few slow waves round the ring shifted by `phase`: the most at the roof halfway
/// along, none at either end, where the band meets the lip and the tunnel, and none on the floor.
fn rough(p: Vec3, (from, to, t): (Vec3, Vec3, f32), (s, phase): (usize, [f32; 2])) -> Vec3 {
    let out = (p - from.lerp(to, t)).normalize_or_zero();
    let theta = TAU * s as f32 / RING_SIDES as f32;
    let wave = 0.5 + 0.25 * ((3.0 * theta + phase[0]).sin() + (5.0 * theta + phase[1]).sin());
    let share = (PI * t).sin() * (out.y + 1.0) * 0.5;
    p + out * (ROUGH * share * wave)
}

/// Returns the run of a band from `throat` to `first` in `buf`: the two ends of each side, the
/// middles of the two rings, and how many strips of at most [`STRIP`] metres it is cut into.
fn run(
    buf: &ShellBuf,
    (throat, first): (&Loop, &Loop),
) -> (Vec<(Vec3, Vec3)>, (Vec3, Vec3), usize) {
    let ends: Vec<(Vec3, Vec3)> = (0..RING_SIDES)
        .map(|s| (buf.position(throat[s]), buf.position(first[s])))
        .collect();
    let middle =
        |pick: fn(&(Vec3, Vec3)) -> Vec3| ends.iter().map(pick).sum::<Vec3>() / RING_SIDES as f32;
    let axis = (middle(|e| e.0), middle(|e| e.1));
    let longest = ends.iter().map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    (ends, axis, (longest / STRIP).ceil().max(1.0) as usize)
}

/// Adds the band of `plan` from `throat`, the ring the wall of its mouth ends on, to `first`, the
/// first ring of its tunnel: rings at most [`STRIP`] metres apart, each vertex roughened, see
/// [`rough`], and kept under the ground past the hole, see [`covered`]. The throat and the first ring
/// are shared with the wall and the tunnel, so the shell stays closed.
pub(super) fn add_band(
    buf: &mut ShellBuf,
    plan: &CavePlan,
    rim: &Rim,
    (throat, first): (&Loop, &Loop),
) {
    let (ends, axis, steps) = run(buf, (throat, first));
    let mut rng = Rng::new(child(plan.seed, 0xB0A));
    let phase = [rng.unit() as f32 * TAU, rng.unit() as f32 * TAU];
    let mut prev = *throat;
    for k in 1..=steps {
        let t = k as f32 / steps as f32;
        let mut place = |s: usize| {
            let p = rough(
                ends[s].0.lerp(ends[s].1, t),
                (axis.0, axis.1, t),
                (s, phase),
            );
            let p = covered(rim, plan, p);
            buf.vertex(p, rock_color(plan.kind, p, plan.seed, 0.2))
        };
        let ring: Loop = if k == steps {
            *first
        } else {
            std::array::from_fn(&mut place)
        };
        for s in 0..RING_SIDES {
            let next = (s + 1) % RING_SIDES;
            quad(buf, [prev[s], prev[next], ring[s], ring[next]], None);
        }
        prev = ring;
    }
}
