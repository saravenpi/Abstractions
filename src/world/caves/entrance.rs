//! The rock around the mouth of a cave, by the kind of mouth: a cliff mouth gets a ring of boulders,
//! a sinkhole a rim of rubble as a collapse leaves, an arch a span of rock across the hole. The back
//! of every hole, where the ramp starts, stays open. Every stone stands on the ground the chunk draws
//! at each of its levels, clear of the cells the hole cuts, so none hangs in the air or over the hole.

use std::f32::consts::{PI, TAU};
use std::iter::once;

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::kind::Mouth;
use super::mesh::rock_color;
use super::mouth::Rim;
use super::plan::CavePlan;
use super::tune::CUT_REACH;
use crate::universe::hash::{Rng, child};

/// Metres of ground left between the cells the hole cuts and the nearest stone.
const CLEAR: f32 = 0.2;

/// Cosine of the turn from the way in beyond which the rim is left bare: the back of the hole,
/// where the ramp starts, stays open to walk in and out.
const OPEN_BACK: f32 = -0.35;

/// Share of the hole radius the arch stands toward the brow, clear of the way in at the back.
const ARCH_AHEAD: f32 = 0.45;

/// Metres between the centres of two stones along an arch: less than the narrowest stone, so the
/// stones overlap into one span.
const ARCH_STEP: f32 = 1.2;

/// Least stones along an arch.
const ARCH_STONES: usize = 9;

/// Half-sizes in metres of the stones at the feet of an arch, across, up and across.
const FOOT: Vec3 = Vec3::new(1.375, 1.125, 1.375);

/// Least and greatest share of its half-size a corner of the widest ring of a stone reaches out to.
const JITTER: (f32, f32) = (0.82, 1.16);

/// Metres the widest ring of a stone lies under the lowest ground under it.
const SINK: f32 = 0.05;

/// Share of the rise of the ground under a stone that it grows taller by, so it still shows over
/// the uphill side of a slope, by no more than its own height: a stone on steep ground stays a
/// boulder half buried uphill, not a spike.
const RISE: f32 = 0.6;

/// Shares of its height and of its width at which the rings of a boulder lie, from its widest ring
/// up: a rounded crown.
const CROWN: [(f32, f32); 3] = [(0.0, 1.0), (0.55, 0.82), (0.9, 0.45)];

/// Corners round each ring of a boulder.
const CORNERS: usize = 8;

/// Places read on the edge of a stone, and as many halfway in, to know ground lies all under it.
const READS: usize = 16;

/// A stone around a mouth, in the frame of the cave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stone {
    /// The middle of its widest ring: its upper half rises from there, its lower half sinks.
    pub centre: Vec3,
    /// Its half-sizes in metres: across, up, and across again.
    pub radii: Vec3,
    /// The seed of its corners.
    pub seed: u64,
}

impl Stone {
    /// Returns the metres from its centre that its widest ring reaches at most.
    pub fn reach(&self) -> f32 {
        self.radii.x.max(self.radii.z) * JITTER.1
    }
}

/// Adds `stone` as a rounded low-poly boulder of colour `col`: rings of [`CORNERS`] corners at the
/// shares of [`CROWN`], a peak over them and a foot under them, so no facet is wider than a metre or so.
fn add_boulder(buf: &mut ShellBuf, stone: &Stone, col: [f32; 4]) {
    let (centre, radii) = (stone.centre, stone.radii);
    let mut rng = Rng::new(stone.seed);
    let mut ring = |(up, wide): (f32, f32)| -> [Vec3; CORNERS] {
        std::array::from_fn(|k| {
            let a = TAU * (k as f32 + up) / CORNERS as f32;
            let j = wide * (JITTER.0 + rng.unit() as f32 * (JITTER.1 - JITTER.0));
            centre + Vec3::new(a.cos() * radii.x * j, radii.y * up, a.sin() * radii.z * j)
        })
    };
    let rings = CROWN.map(&mut ring);
    let (top, bot) = (centre + Vec3::Y * radii.y, centre - Vec3::Y * radii.y * 0.7);
    let mut face =
        |(a, b, c): (Vec3, Vec3, Vec3)| buf.push_tri((a, b, c), (a + b + c) / 3.0 - centre, col);
    for k in 0..CORNERS {
        let n = (k + 1) % CORNERS;
        face((rings[0][n], rings[0][k], bot));
        for [low, high] in [[rings[0], rings[1]], [rings[1], rings[2]]] {
            face((low[k], low[n], high[k]));
            face((high[k], low[n], high[n]));
        }
        face((rings[2][k], rings[2][n], top));
    }
}

/// Returns `stone` stood over the flat point `at` on the ground every level of the chunk draws, read
/// on the apron of `rim`, see [`Rim::extent`]: its widest ring [`SINK`] under the lowest ground
/// anywhere under it, so no part of it hangs over the ground at any level, and taller by [`RISE`] of
/// the rise of the ground under it. Nothing when part of it lies off the apron.
fn seat(rim: &Rim, at: Vec2, stone: Stone) -> Option<Stone> {
    let reach = stone.reach();
    let ways = (0..READS).map(|k| Vec2::from_angle(TAU * k as f32 / READS as f32));
    let mut reads = once(Vec2::ZERO).chain(ways.flat_map(|way| [way * reach, way * reach * 0.5]));
    let (low, high) = rim.extent(at, reach)?;
    reads.all(|off| rim.covers(at + off)).then(|| Stone {
        centre: Vec3::new(at.x, low - SINK, at.y),
        radii: stone.radii + Vec3::Y * ((high - low) * RISE).min(stone.radii.y),
        ..stone
    })
}

/// Returns `count` stones of half-size `size` to `size * 1.6` on the ground around the mouth of
/// `plan`, around the brow and the sides, never at the back where the ramp starts, each clear of the
/// cells its hole cuts and stood on the ground of the `rim`, see [`seat`].
fn ring(plan: &CavePlan, rim: &Rim, (count, size): (usize, f32)) -> Vec<Stone> {
    let mut rng = Rng::new(child(plan.seed, 0xB01D));
    let mut out = Vec::with_capacity(count);
    for k in 0..count {
        let way = Vec2::from_angle(TAU * k as f32 / count as f32);
        let grow = Vec3::new(rng.unit() as f32, rng.unit() as f32, rng.unit() as f32) * 0.6;
        let stone = Stone {
            centre: Vec3::ZERO,
            radii: Vec3::new(size, size * 0.75, size) * (Vec3::ONE + grow),
            seed: child(plan.seed, 0xC01 + k as u64),
        };
        if way.dot(plan.forward()) <= OPEN_BACK {
            continue;
        }
        let at = way * (plan.hole() + CUT_REACH + CLEAR + stone.reach());
        out.extend(seat(rim, at, stone));
    }
    out
}

/// Returns the stones around the mouth of `plan` that its kind of mouth has, stood on the ground of
/// the `rim` of its hole: a ring of boulders, a rim of rubble, or the few boulders beside an arch.
pub(super) fn stones(plan: &CavePlan, rim: &Rim) -> Vec<Stone> {
    let shape = match plan.mouth {
        Mouth::Cliff => (12, 0.85),
        Mouth::Sinkhole => (22, 0.55),
        Mouth::Arch => (8, 0.8),
    };
    ring(plan, rim, shape)
}

/// Returns the feet of the arch of `plan`: the ends of the `rim` of its hole furthest to its left and
/// to its right, moved toward the brow, each stood on the ground as a stone of [`FOOT`] is.
fn arch_feet(plan: &CavePlan, rim: &Rim) -> Option<[Vec3; 2]> {
    let shift = plan.forward() * (plan.hole() * ARCH_AHEAD);
    let ends = || rim.edges.iter().flatten().map(|p| p.xz());
    let toward = |way: Vec2| {
        let along = |p: &Vec2| p.normalize_or_zero().dot(way);
        ends().max_by(|p, q| along(p).total_cmp(&along(q)))
    };
    let foot = |way: Vec2| {
        let stone = Stone {
            centre: Vec3::ZERO,
            radii: FOOT,
            seed: 0,
        };
        seat(rim, toward(way)? + shift, stone).map(|s| s.centre)
    };
    let across = plan.forward().perp();
    Some([foot(across)?, foot(-across)?])
}

/// Adds a rock arch across the hole of `plan`: stones on a half circle from its foot on the left of
/// the rim to its foot on the right, standing toward the brow so the way in at the back passes under
/// nothing. Its feet stand on the ground and its stones lie close enough to overlap.
fn add_arch(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    let Some([left, right]) = arch_feet(plan, rim) else {
        return;
    };
    let rise = plan.hole() * 0.8 + 1.0;
    let half = left.xz().distance(right.xz()) / 2.0;
    let arc = PI * (3.0 * (half + rise) - ((3.0 * half + rise) * (half + 3.0 * rise)).sqrt()) / 2.0;
    let count = ((arc / ARCH_STEP).ceil() as usize).max(ARCH_STONES);
    for k in 0..count {
        let lift = (k as f32 / (count - 1) as f32 * PI).sin();
        let centre = left.lerp(right, k as f32 / (count - 1) as f32) + Vec3::Y * (lift * rise);
        let stone = Stone {
            centre,
            radii: FOOT * (1.0 - lift * 0.2),
            seed: child(plan.seed, 0xA4C + k as u64),
        };
        add_boulder(buf, &stone, rock_color(plan.kind, centre, plan.seed, 0.5));
    }
}

/// Adds the rock around the mouth of `plan` that its kind of mouth has, on the `rim` of its hole.
pub(super) fn add_entrance(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    for stone in stones(plan, rim) {
        add_boulder(
            buf,
            &stone,
            rock_color(plan.kind, stone.centre, plan.seed, 0.2),
        );
    }
    if plan.mouth == Mouth::Arch {
        add_arch(buf, plan, rim);
    }
}
